//! 📨️ Drawing content leaves the component that owns the drawing store in bounded pages: the owner answers
//! [`drawing_scene_page`], the reader keeps the pages in a cache of its own, addressed by the handle, which is the
//! content hash of the drawing. A complete entry is never read again, a page that does not continue its entry is
//! dropped, and a reader cancels by asking for no further page.

use super::{claim_free_scene, DrawingHandle};
use semio_framework_pack_json::{JsonMemberPolicy, Value};
use semio_framework_value::DslValue;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

/// 📏️ The most scene text one answer carries: below one extension turn's grant and a reader's 16 KiB raw command quota.
pub const DRAWING_SCENE_PAGE_BYTES: usize = 8 * 1024;
/// 🧱️ The most scene text one drawing may cross with; later nodes are counted as omitted.
pub const DRAWING_SCENE_MAXIMUM_BYTES: usize = 4 * 1024 * 1024;
/// 🗄️ The most scene text the reader keeps; the oldest drawings are read again when they return.
pub const DRAWING_SCENE_CACHE_BYTES: usize = 64 * 1024 * 1024;
/// 🗃️ The most drawings the reader remembers, whether read, in flight or refused.
pub const DRAWING_SCENE_CACHE_ENTRIES: usize = 4096;
/// ⏰️ How long one page request waits for its answer.
pub const DRAWING_SCENE_PAGE_DEADLINE_MS: u64 = 5_000;
/// 🔂️ How often an unanswered page is asked for again before the reader gives up; a page is addressed by the content
/// hash of its drawing and its first byte, so asking twice is harmless.
pub const DRAWING_SCENE_PAGE_RETRIES: u32 = 2;
/// 🔕️ Why a drawing is shown as unreadable once every request for a page stayed unanswered.
pub const DRAWING_SCENE_NO_ANSWER: &str = "no answer after 3 requests / keine Antwort nach 3 Anfragen";

/// 📄️ One page of the flattened scene of a drawing: one JSON node per line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawingScenePage {
    pub handle: String,
    pub from: usize,
    pub total: usize,
    pub omitted: usize,
    pub page: String,
}

struct SceneText {
    handle: String,
    text: String,
    omitted: usize,
}

static PAGED: LazyLock<Mutex<Option<SceneText>>> = LazyLock::new(|| Mutex::new(None));

fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn scene_text(handle: &str) -> Result<SceneText, String> {
    let scene = claim_free_scene(&DrawingHandle(handle.to_string()))?;
    let mut text = String::new();
    let mut omitted = 0;
    for node in &scene.nodes {
        let row = serde_json::to_string(node).map_err(|error| error.to_string())?;
        if omitted > 0 || text.len() + row.len() + 1 > DRAWING_SCENE_MAXIMUM_BYTES {
            omitted += 1;
            continue;
        }
        text.push_str(&row);
        text.push('\n');
    }
    Ok(SceneText { handle: handle.to_string(), text, omitted })
}

/// 📤️ The owner's answer to one page request, from byte `from` of the scene text of `handle`.
pub fn drawing_scene_page(handle: &str, from: usize) -> Result<DrawingScenePage, String> {
    let mut paged = held(&PAGED);
    if from == 0 || paged.as_ref().is_none_or(|scene| scene.handle != handle) {
        *paged = Some(scene_text(handle)?);
    }
    let Some(scene) = paged.as_ref() else { return Err("drawing scene is unavailable".into()) };
    if from > scene.text.len() || !scene.text.is_char_boundary(from) {
        return Err("drawing scene page is outside the scene".into());
    }
    let mut to = scene.text.len().min(from + DRAWING_SCENE_PAGE_BYTES);
    while !scene.text.is_char_boundary(to) {
        to -= 1;
    }
    Ok(DrawingScenePage { handle: handle.to_string(), from, total: scene.text.len(), omitted: scene.omitted, page: scene.text[from..to].to_string() })
}

/// 🚦️ What the reader holds of one drawing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrawingSceneRead {
    pub text: String,
    pub total: Option<usize>,
    pub omitted: usize,
    pub error: Option<String>,
    /// How often the page now awaited has been asked for again.
    pub attempt: u32,
}

impl DrawingSceneRead {
    pub fn complete(&self) -> bool {
        self.total == Some(self.text.len())
    }
    /// 🔚️ Nothing more will be asked for: every page arrived or the owner refused.
    pub fn settled(&self) -> bool {
        self.complete() || self.error.is_some()
    }
    /// 🧱️ The nodes that have arrived whole, as JSON texts in paint order.
    pub fn nodes(&self) -> impl Iterator<Item = &str> {
        self.text.split_inclusive('\n').filter_map(|row| row.strip_suffix('\n'))
    }
}

#[derive(Default)]
struct Cache {
    reads: BTreeMap<String, DrawingSceneRead>,
    order: VecDeque<String>,
    bytes: usize,
}

impl Cache {
    fn entry(&mut self, handle: &str) -> &mut DrawingSceneRead {
        if !self.reads.contains_key(handle) {
            while self.order.len() >= DRAWING_SCENE_CACHE_ENTRIES {
                let Some(oldest) = self.order.pop_front() else { break };
                if let Some(read) = self.reads.remove(&oldest) {
                    self.bytes -= read.text.len();
                }
            }
            self.order.push_back(handle.to_string());
        }
        self.reads.entry(handle.to_string()).or_default()
    }
    fn evict(&mut self, keep: &str) {
        while self.bytes > DRAWING_SCENE_CACHE_BYTES {
            let Some(oldest) = self.order.pop_front() else { return };
            if oldest == keep {
                self.order.push_back(oldest);
                continue;
            }
            if let Some(read) = self.reads.remove(&oldest) {
                self.bytes -= read.text.len();
            }
        }
    }
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(|| Mutex::new(Cache::default()));
static AWAITED: LazyLock<Mutex<BTreeMap<String, BTreeSet<String>>>> = LazyLock::new(|| Mutex::new(BTreeMap::new()));

/// 🔎️ What the reader holds of `handle`, `None` before the first request.
pub fn drawing_scene_read(handle: &str) -> Option<DrawingSceneRead> {
    held(&CACHE).reads.get(handle).cloned()
}

/// 🎟️ Marks the first request of `handle`; `false` when it was asked for before.
pub fn begin_drawing_scene_read(handle: &str) -> bool {
    let mut cache = held(&CACHE);
    if cache.reads.contains_key(handle) {
        return false;
    }
    cache.entry(handle);
    true
}

/// 📥️ Keeps a page that continues what is held; answers the byte to ask for next, `None` once complete or when the
/// page continues nothing. A page that arrives after the reader gave up still counts.
pub fn accept_drawing_scene_page(page: &DrawingScenePage) -> Option<usize> {
    let mut cache = held(&CACHE);
    let read = cache.entry(&page.handle);
    let refused = read.error.as_deref().is_some_and(|error| error != DRAWING_SCENE_NO_ANSWER);
    if read.complete() || refused || page.from != read.text.len() || page.total > DRAWING_SCENE_MAXIMUM_BYTES || page.from + page.page.len() > page.total {
        return None;
    }
    read.text.push_str(&page.page);
    read.total = Some(page.total);
    read.omitted = page.omitted;
    read.error = None;
    read.attempt = 0;
    let next = (!read.complete() && !page.page.is_empty()).then_some(read.text.len());
    if next.is_none() && !read.complete() {
        read.error = Some("drawing scene stopped before its end".into());
    }
    cache.bytes += page.page.len();
    cache.evict(&page.handle);
    next
}

/// 🧽️ Drops what is held of `handle`, so that a drawing whose read failed is asked for again when it returns.
pub fn forget_drawing_scene_read(handle: &str) {
    let mut cache = held(&CACHE);
    if let Some(read) = cache.reads.remove(handle) {
        cache.bytes -= read.text.len();
        cache.order.retain(|held| held != handle);
    }
}

/// 🚨️ Keeps the owner's refusal, shown in the preview and in the export.
pub fn refuse_drawing_scene(handle: &str, message: &str) {
    let mut cache = held(&CACHE);
    let read = cache.entry(handle);
    if !read.complete() {
        read.error = Some(message.to_string());
    }
}

/// ⏭️ The drawing of an evaluation to ask for next and the byte to start at: the first nobody asked for, and with
/// `resume` also one that is still arriving.
pub fn next_drawing_scene_request(eval_json: &str, resume: bool) -> Option<(String, usize)> {
    evaluated_drawing_handles(eval_json).into_iter().find_map(|handle| {
        if begin_drawing_scene_read(&handle) {
            return Some((handle, 0));
        }
        let read = drawing_scene_read(&handle).filter(|read| resume && !read.settled())?;
        Some((handle, read.text.len()))
    })
}

/// 🔁️ Forgets the refused drawings of a settled evaluation, so that each settled evaluation asks for them once more.
pub fn retry_refused_drawing_scenes(eval_json: &str) {
    for handle in evaluated_drawing_handles(eval_json) {
        if drawing_scene_read(&handle).is_some_and(|read| read.error.is_some()) {
            forget_drawing_scene_read(&handle);
        }
    }
}

/// ✉️ The `readScene` request of one page. Its fields return on `flowEvalResolve`, which names the window.
pub fn drawing_scene_request_json(window_id: &str, window_kind_id: &str, handle: &str, from: usize) -> String {
    let number = |number: u64| semio_framework_value::ToValue::to_value(&number);
    let text = |text: &str| DslValue::String(text.into());
    semio_framework_pack_json::to_json_string(&DslValue::object([("windowId".to_string(), text(window_id)), ("windowKindId".to_string(), text(window_kind_id)), ("nodeHash".to_string(), number(0)), ("drawScene".to_string(), text(handle)), ("from".to_string(), number(from as u64))]))
}

/// ⏲️ The `flowEvalResolve` arguments a reader sends itself [`DRAWING_SCENE_PAGE_DEADLINE_MS`] after a page request:
/// the request's own fields and, as its `output`, which request is overdue if nothing has arrived by then.
pub fn drawing_scene_deadline(request_json: &str) -> Option<DslValue> {
    let request = semio_framework_pack_json::from_json_str::<DslValue>(request_json, JsonMemberPolicy::Reject).ok()?;
    let handle = request.get("drawScene")?.as_str()?.to_string();
    let from = request.get("from")?.as_u64()?;
    let attempt = drawing_scene_read(&handle).map_or(0, |read| read.attempt);
    let number = |number: u64| semio_framework_value::ToValue::to_value(&number);
    let overdue = DslValue::object([("drawDeadline".to_string(), number(u64::from(attempt))), ("handle".to_string(), DslValue::String(handle)), ("from".to_string(), number(from))]);
    let DslValue::Object(mut fields) = request else { return None };
    fields.push(("output".to_string(), overdue));
    Some(DslValue::Object(fields))
}

/// 🏷️ The drawing an answered page or an expired deadline is about, `None` for any other value.
pub fn drawing_scene_answer_of(output: &DslValue) -> Option<String> {
    if let Some(page) = drawing_scene_page_of(output) {
        return Some(page.handle);
    }
    output.get("drawDeadline")?;
    Some(output.get("handle")?.as_str()?.to_string())
}

/// 🗜️ What one `flowEvalResolve` of a page request leaves to ask, as handle and first byte: after a page its
/// successor or the next drawing, after an expired deadline the same page again until the retries are spent, after a
/// refusal the next drawing. A drawing the evaluation no longer names is never asked for again.
pub fn answer_drawing_scene_read(handle: &str, output: &DslValue, fault: Option<&str>, eval_json: &str) -> Option<(String, usize)> {
    let number = |key: &str| output.get(key).and_then(DslValue::as_u64);
    if fault.is_none() {
        if let (Some(attempt), Some(from)) = (number("drawDeadline"), number("from")) {
            return expire_drawing_scene_read(handle, usize::try_from(from).ok()?, u32::try_from(attempt).ok()?, eval_json);
        }
        if let Some(page) = drawing_scene_page_of(output).filter(|page| page.handle == handle) {
            return follow_drawing_scene_page(&page, eval_json);
        }
    }
    refuse_drawing_scene(handle, fault.unwrap_or("no page was answered"));
    evaluated_drawing_handles(eval_json).iter().any(|current| current == handle).then(|| next_drawing_scene_request(eval_json, false)).flatten()
}

/// ⌛️ The deadline of the request that asked for byte `from` as its `attempt`-th retry passed: stale when the page
/// arrived or a newer request replaced it, else the page is asked for again, else the drawing is given up.
pub fn expire_drawing_scene_read(handle: &str, from: usize, attempt: u32, eval_json: &str) -> Option<(String, usize)> {
    if !evaluated_drawing_handles(eval_json).iter().any(|current| current == handle) {
        if drawing_scene_read(handle).is_some_and(|read| !read.complete()) {
            forget_drawing_scene_read(handle);
        }
        return None;
    }
    {
        let mut cache = held(&CACHE);
        let read = cache.reads.get_mut(handle)?;
        if read.settled() || read.text.len() != from || read.attempt != attempt {
            return None;
        }
        if attempt < DRAWING_SCENE_PAGE_RETRIES {
            read.attempt += 1;
            return Some((handle.to_string(), from));
        }
        read.error = Some(DRAWING_SCENE_NO_ANSWER.to_string());
    }
    next_drawing_scene_request(eval_json, false)
}

/// 📮️ An export waits for the drawing of `handle` before its file of `format` can be written.
pub fn await_drawing_export(handle: &str, format: &str) {
    held(&AWAITED).entry(handle.to_string()).or_default().insert(format.to_string());
}

/// 📦️ The formats to export now, each handed out once: the awaited drawing arrived, was given up or left the
/// evaluation, so that a repeated or late answer cannot download a file twice.
pub fn take_drawing_exports(handle: &str, eval_json: &str) -> Vec<String> {
    let waiting = drawing_scene_read(handle).is_some_and(|read| !read.settled()) && evaluated_drawing_handles(eval_json).iter().any(|current| current == handle);
    if waiting {
        return Vec::new();
    }
    held(&AWAITED).remove(handle).map_or_else(Vec::new, |formats| formats.into_iter().collect())
}

/// 📬️ The page an answer of `readScene` carries, `None` for any other value.
pub fn drawing_scene_page_of(output: &DslValue) -> Option<DrawingScenePage> {
    let number = |key: &str| output.get(key).and_then(DslValue::as_u64).and_then(|number| usize::try_from(number).ok());
    Some(DrawingScenePage { handle: output.get("handle")?.as_str()?.to_string(), from: number("from")?, total: number("total")?, omitted: number("omitted")?, page: output.get("page")?.as_str()?.to_string() })
}

/// 📥️ Keeps one answered page and names what to ask next: its next page, else the next drawing of the evaluation. A
/// drawing the evaluation no longer names is forgotten, which is how a superseded read ends.
pub fn follow_drawing_scene_page(page: &DrawingScenePage, eval_json: &str) -> Option<(String, usize)> {
    let next = accept_drawing_scene_page(page);
    if !evaluated_drawing_handles(eval_json).contains(&page.handle) {
        if drawing_scene_read(&page.handle).is_some_and(|read| !read.complete()) {
            forget_drawing_scene_read(&page.handle);
        }
        return None;
    }
    match next {
        Some(from) => Some((page.handle.clone(), from)),
        None if drawing_scene_read(&page.handle).is_some_and(|read| read.settled()) => next_drawing_scene_request(eval_json, false),
        None => None,
    }
}

/// 🏠️ For an evaluation that ran in this process, which therefore owns its drawings: reads each of them whole. A
/// process that holds none of them reads nothing.
pub fn read_owned_drawing_scenes(eval_json: &str) {
    for handle in evaluated_drawing_handles(eval_json) {
        if drawing_scene_read(&handle).is_some_and(|read| read.complete()) {
            continue;
        }
        let Ok(mut page) = drawing_scene_page(&handle, 0) else { continue };
        forget_drawing_scene_read(&handle);
        while let Some(from) = accept_drawing_scene_page(&page) {
            let Ok(next) = drawing_scene_page(&handle, from) else { break };
            page = next;
        }
    }
}

/// 🎬️ The scene of a completely read drawing, in the shape the preview and the export writers consume.
pub fn drawing_scene_json(handle: &str) -> Option<String> {
    let read = drawing_scene_read(handle).filter(DrawingSceneRead::complete)?;
    let nodes: Vec<&str> = read.nodes().collect();
    Some(format!("{{\"width\":0.0,\"height\":0.0,\"nodes\":[{}]}}", nodes.join(",")))
}

/// 🔎️ The handles of every `draw.drawing` value of an evaluation, ascending and without repeats.
pub fn evaluated_drawing_handles(eval_json: &str) -> Vec<String> {
    fn visit(value: &Value, handles: &mut std::collections::BTreeSet<String>) {
        match value {
            Value::Object(map) => {
                if map.get("$schema").and_then(|entry| entry.as_str()) == Some("draw.drawing") {
                    if let Some(handle) = map.get("handle").and_then(|entry| entry.as_str()) {
                        handles.insert(handle.to_string());
                    }
                }
                map.iter().for_each(|(_, entry)| visit(entry, handles));
            }
            Value::Array(items) => items.iter().for_each(|item| visit(item, handles)),
            _ => {}
        }
    }
    let mut handles = std::collections::BTreeSet::new();
    if let Ok(value) = semio_framework_pack_json::parse(eval_json, JsonMemberPolicy::Reject) {
        visit(&value, &mut handles);
    }
    handles.into_iter().collect()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
