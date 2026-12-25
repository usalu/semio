//! 🔎️ Find and replace over every story: `findNext`, `findPrevious`, `replaceText`, `replaceAllText` and `setFind`, which
//! the Find panel writes its fields with. Matching compares Unicode scalars, without case by simple case folding; a
//! replacement keeps the style of the match's start, and one command is one undo step. The search is app config, so the
//! panel and every window read the same one.

use crate::config::{LayoutConfig, LayoutConfigMutation, LayoutFindState};
use crate::faults::{FIND_FIELD_UNKNOWN, FIND_QUERY_REQUIRED};
use crate::modes::edit::windows::blueprint::config::{LayoutBlueprintWindowConfigOwner, LayoutWindowConfigMutation, LayoutWindowConfigPatch};
use crate::modes::edit::windows::blueprint::LAYOUT_PLAY_WINDOW_BLUEPRINT;
use crate::modes::edit::windows::config_record::LayoutFraming;
use crate::modes::edit::windows::zoom::{frame_extent, PADDING};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_layout_layout_engine::frame_holding::FrameHolding;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, Locale, ViewModel, WindowConfigMutation};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, Page, TextStory};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_content_2::edit_story::EditStory;

/// ⏭️ `findNext` — selects the next match; without a query it repeats the last search.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "find-next")]
pub struct FindNext {
    #[value(default)]
    pub query: Option<String>,
    #[value(default)]
    pub match_case: Option<bool>,
    #[value(default)]
    pub whole_word: Option<bool>,
    /// ↔️ Shift+Enter in the query field: the match before instead.
    #[value(default)]
    pub reverse: Option<bool>,
}

/// ⏮️ `findPrevious` — selects the match before the current one.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "find-previous")]
pub struct FindPrevious {
    #[value(default)]
    pub query: Option<String>,
    #[value(default)]
    pub match_case: Option<bool>,
    #[value(default)]
    pub whole_word: Option<bool>,
}

/// 🔁️ `replaceText` — replaces the current match and selects the next one.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "replace-text")]
pub struct ReplaceText {
    #[value(default)]
    pub query: Option<String>,
    #[value(default)]
    pub replacement: Option<String>,
    #[value(default)]
    pub match_case: Option<bool>,
    #[value(default)]
    pub whole_word: Option<bool>,
}

/// 🔂️ `replaceAllText` — replaces every match of every story as one step.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "replace-all-text")]
pub struct ReplaceAllText {
    #[value(default)]
    pub query: Option<String>,
    #[value(default)]
    pub replacement: Option<String>,
    #[value(default)]
    pub match_case: Option<bool>,
    #[value(default)]
    pub whole_word: Option<bool>,
}

/// ✏️ `setFind` — writes one field of the search (`replacement`, `matchCase`, `wholeWord`) without moving.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-find")]
pub struct SetFind {
    pub field: String,
    #[value(default)]
    pub value: String,
}

impl SetFind {
    /// 🔎️ A new text in the query field searches at once; every other write only stores.
    pub fn request(&self) -> Option<FindRequest<'_>> {
        (self.field == "query" && !self.value.is_empty()).then(|| FindRequest { action: FindAction::Next, query: Some(&self.value), replacement: None, match_case: None, whole_word: None })
    }
}

/// 🎬️ What one find command does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindAction {
    Next,
    Previous,
    Replace,
    ReplaceAll,
}

/// 📨️ One find command's action and arguments.
#[derive(Clone, Copy, Debug)]
pub struct FindRequest<'a> {
    pub action: FindAction,
    pub query: Option<&'a str>,
    pub replacement: Option<&'a str>,
    pub match_case: Option<bool>,
    pub whole_word: Option<bool>,
}

impl FindNext {
    pub fn request(&self) -> FindRequest<'_> {
        let action = if self.reverse == Some(true) { FindAction::Previous } else { FindAction::Next };
        FindRequest { action, query: self.query.as_deref(), replacement: None, match_case: self.match_case, whole_word: self.whole_word }
    }
}

impl FindPrevious {
    pub fn request(&self) -> FindRequest<'_> {
        FindRequest { action: FindAction::Previous, query: self.query.as_deref(), replacement: None, match_case: self.match_case, whole_word: self.whole_word }
    }
}

impl ReplaceText {
    pub fn request(&self) -> FindRequest<'_> {
        FindRequest { action: FindAction::Replace, query: self.query.as_deref(), replacement: self.replacement.as_deref(), match_case: self.match_case, whole_word: self.whole_word }
    }
}

impl ReplaceAllText {
    pub fn request(&self) -> FindRequest<'_> {
        FindRequest { action: FindAction::ReplaceAll, query: self.query.as_deref(), replacement: self.replacement.as_deref(), match_case: self.match_case, whole_word: self.whole_word }
    }
}

/// 🔡️ Simple case folding: one scalar for one scalar.
fn fold(scalar: char) -> char {
    let mut upper = scalar.to_uppercase();
    let base = match (upper.next(), upper.next()) {
        (Some(single), None) => single,
        _ => scalar,
    };
    let mut lower = base.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(single), None) => single,
        _ => base,
    }
}

fn combining(scalar: char) -> bool {
    matches!(scalar, '\u{0300}'..='\u{036F}' | '\u{1AB0}'..='\u{1AFF}' | '\u{1DC0}'..='\u{1DFF}' | '\u{20D0}'..='\u{20FF}' | '\u{FE20}'..='\u{FE2F}')
}

fn word(scalar: char) -> bool {
    scalar.is_alphanumeric() || scalar == '_' || combining(scalar)
}

/// 🔎️ The non-overlapping matches of `query` in `text` as `(offset, length)` in scalars. A match never ends before a
/// combining mark of its last letter.
pub fn matches(text: &str, query: &str, match_case: bool, whole_word: bool) -> Vec<(usize, usize)> {
    let scalar = |value: char| if match_case { value } else { fold(value) };
    let source: Vec<char> = text.chars().collect();
    let haystack: Vec<char> = source.iter().copied().map(scalar).collect();
    let needle: Vec<char> = query.chars().map(scalar).collect();
    let mut found = Vec::new();
    let mut at = 0;
    while !needle.is_empty() && at + needle.len() <= haystack.len() {
        let end = at + needle.len();
        let bounded = source.get(end).is_none_or(|next| !combining(*next)) && (!whole_word || (at == 0 || !word(source[at - 1])) && source.get(end).is_none_or(|next| !word(*next)));
        if haystack[at..end] == needle[..] && bounded {
            found.push((at, needle.len()));
            at = end;
        } else {
            at += 1;
        }
    }
    found
}

/// 🪟️ Where a match is shown: the page, the frame and the area `[x, y, width, height]` to bring into view.
#[derive(Clone, Debug, PartialEq)]
pub struct FindPlace {
    pub page_id: String,
    pub frame_id: String,
    pub area: [f64; 4],
}

fn text_frames<'a>(document: &'a LayoutSnapshot, story_id: &'a str) -> impl Iterator<Item = (&'a Page, &'a Frame, bool)> + 'a {
    let shows = move |frame: &&Frame| matches!(frame, Frame::Text { story_id: shown, .. } if shown == story_id);
    let local = document.pages.iter().flat_map(move |page| page.frames.iter().filter(shows).map(move |frame| (page, frame, true)));
    let inherited = document.pages.iter().filter_map(move |page| page.parent_page_id.as_ref().and_then(|id| document.parent_pages.iter().find(|parent| parent.id == *id)).map(|parent| (page, parent))).flat_map(move |(page, parent)| parent.frames.iter().filter(shows).map(move |frame| (page, frame, false)));
    local.chain(inherited)
}

/// 🧭️ The frame a match of `story_id` is shown at; `None` for a story no frame shows.
pub fn place_of(document: &LayoutSnapshot, story_id: &str) -> Option<FindPlace> {
    let followed: std::collections::HashSet<&str> = text_frames(document, story_id).filter_map(|(_, frame, _)| match frame { Frame::Text { thread_next, .. } => thread_next.as_deref(), _ => None }).collect();
    let (page, frame, _) = text_frames(document, story_id).find(|(_, frame, _)| !followed.contains(frame.id())).or_else(|| text_frames(document, story_id).next())?;
    Some(FindPlace { page_id: page.id.clone(), frame_id: frame.id().to_owned(), area: frame_extent(frame.bounds()) })
}

/// 🔒️ A story every one of whose frames is locked keeps its text.
fn locked(document: &LayoutSnapshot, story_id: &str) -> bool {
    let mut frames = text_frames(document, story_id).peekable();
    frames.peek().is_some() && frames.all(|(page, frame, local)| if local { semio_s_artifact_layout_layout_model::frame_edits_blocked(document, page, frame) } else { frame.locked() })
}

/// 📤️ What one find command publishes.
#[derive(Debug)]
pub struct FindStep {
    pub mutations: Vec<LayoutMutation>,
    pub state: LayoutFindState,
    pub target: Option<FindPlace>,
    /// 📍️ The story and byte of the match in the committed text, for the frame that really holds it.
    pub probe: Option<(String, usize)>,
    pub notice: String,
}

fn remembered(request: FindRequest<'_>, stored: Option<&LayoutFindState>) -> Result<LayoutFindState, Fault> {
    let Some(query) = request.query.filter(|query| !query.is_empty()) else {
        let mut state = stored.filter(|stored| !stored.query.is_empty()).cloned().ok_or_else(|| FIND_QUERY_REQUIRED.fault())?;
        if let Some(replacement) = request.replacement.filter(|replacement| !replacement.is_empty()) {
            state.replacement = replacement.into();
        }
        return Ok(state);
    };
    let mut state = stored.filter(|stored| stored.query == query).cloned().unwrap_or_default();
    state.query = query.into();
    if let Some(replacement) = request.replacement {
        state.replacement = replacement.into();
    }
    state.match_case = request.match_case.unwrap_or_else(|| stored.is_some_and(|stored| stored.match_case));
    state.whole_word = request.whole_word.unwrap_or_else(|| stored.is_some_and(|stored| stored.whole_word));
    if request.replacement.is_none() {
        state.replacement = stored.map(|stored| stored.replacement.clone()).unwrap_or_default();
    }
    Ok(state)
}

fn edit(story: &TextStory, at: usize, length: usize, replacement: &str) -> Option<LayoutMutation> {
    let unchanged = story.content.chars().skip(at).take(length).eq(replacement.chars());
    (!unchanged).then(|| LayoutMutation::EditStory(EditStory { id: story.id.clone(), offset: at, delete: length, insert: replacement.into() }))
}

fn replaced_content(content: &str, at: usize, length: usize, replacement: &str) -> String {
    content.chars().take(at).chain(replacement.chars()).chain(content.chars().skip(at + length)).collect()
}

/// 🔎️ Every match `(story, offset, length)` of `state` in the stories a frame shows, in story and text order. `content`
/// overrides the text of one story.
fn hits_over(document: &LayoutSnapshot, state: &LayoutFindState, content: impl Fn(usize) -> Option<String>) -> Vec<(usize, usize, usize)> {
    let mut hits = Vec::new();
    for (index, story) in document.stories.iter().enumerate() {
        if place_of(document, &story.id).is_some() {
            let changed = content(index);
            hits.extend(matches(changed.as_deref().unwrap_or(&story.content), &state.query, state.match_case, state.whole_word).into_iter().map(|(at, length)| (index, at, length)));
        }
    }
    hits
}

/// 🔢️ Which match the search stands on (from 1, `None` between matches) and how many there are.
pub fn position(document: &LayoutSnapshot, state: &LayoutFindState) -> (Option<usize>, usize) {
    let hits = hits_over(document, state, |_| None);
    let current = hits.iter().position(|(story, at, length)| document.stories[*story].id == state.story_id && *at == state.at as usize && *length == state.length as usize);
    (current.map(|at| at + 1), hits.len())
}

/// 🔦️ The bytes `(story, from, to)` of the current match, while it still is one.
pub fn highlight(document: &LayoutSnapshot, state: &LayoutFindState) -> Option<(String, usize, usize)> {
    let story = document.stories.iter().find(|story| story.id == state.story_id)?;
    let (at, length) = (state.at as usize, state.length as usize);
    if !matches(&story.content, &state.query, state.match_case, state.whole_word).contains(&(at, length)) {
        return None;
    }
    let byte = |at: usize| story.content.char_indices().nth(at).map_or(story.content.len(), |(byte, _)| byte);
    Some((story.id.clone(), byte(at), byte(at + length)))
}

fn say(locale: Locale, en: String, de: String) -> String {
    if matches!(locale, Locale::De) { de } else { en }
}

fn replace_all(document: &LayoutSnapshot, mut state: LayoutFindState, locale: Locale) -> FindStep {
    let (mut mutations, mut replaced, mut kept) = (Vec::new(), 0usize, 0usize);
    for story in &document.stories {
        let found = matches(&story.content, &state.query, state.match_case, state.whole_word);
        if locked(document, &story.id) {
            kept += found.len();
            continue;
        }
        replaced += found.len();
        mutations.extend(found.into_iter().rev().filter_map(|(at, length)| edit(story, at, length, &state.replacement)));
    }
    (state.story_id, state.at, state.length) = (String::new(), 0, 0);
    let mut notice = say(locale, format!("Replaced {replaced} matches."), format!("{replaced} Treffer ersetzt."));
    if kept > 0 {
        notice.push(' ');
        notice.push_str(&say(locale, format!("{kept} matches in locked stories stay."), format!("{kept} Treffer in gesperrten Textflüssen bleiben.")));
    }
    FindStep { mutations, state, target: None, probe: None, notice }
}

/// 🚦️ Runs one find command over the committed document from the remembered search.
pub fn run(request: FindRequest<'_>, document: &LayoutSnapshot, stored: Option<&LayoutFindState>, locale: Locale) -> Result<FindStep, Fault> {
    let mut state = remembered(request, stored)?;
    if request.action == FindAction::ReplaceAll {
        return Ok(replace_all(document, state, locale));
    }
    let current = document.stories.iter().position(|story| story.id == state.story_id);
    let (mut mutations, mut changed, mut kept, mut shift) = (Vec::new(), None, false, None);
    let (mut from, previous) = (current.map(|story| (story, state.at as usize + state.length as usize)), current.map(|story| (story, state.at as usize)));
    if let (FindAction::Replace, Some(index)) = (request.action, current) {
        let story = &document.stories[index];
        let (at, length) = (state.at as usize, state.length as usize);
        if matches(&story.content, &state.query, state.match_case, state.whole_word).contains(&(at, length)) {
            if locked(document, &story.id) {
                kept = true;
            } else {
                mutations.extend(edit(story, at, length, &state.replacement));
                changed = Some((index, replaced_content(&story.content, at, length, &state.replacement)));
                from = Some((index, at + state.replacement.chars().count()));
                shift = Some((index, at + state.replacement.chars().count(), state.replacement.chars().count(), length));
            }
        }
    } else if request.action == FindAction::Replace {
        from = None;
    }
    let hits = hits_over(document, &state, |index| changed.as_ref().filter(|(changed, _)| *changed == index).map(|(_, content): &(usize, String)| content.clone()));
    let chosen = if request.action == FindAction::Previous {
        previous.and_then(|previous| hits.iter().rposition(|(story, at, _)| (*story, *at) < previous)).or_else(|| hits.len().checked_sub(1))
    } else {
        from.and_then(|from| hits.iter().position(|(story, at, _)| (*story, *at) >= from)).or_else(|| (!hits.is_empty()).then_some(0))
    };
    let mut probe = None;
    let target = chosen.and_then(|chosen| {
        let (index, at, length) = hits[chosen];
        let story = &document.stories[index];
        (state.story_id, state.at, state.length) = (story.id.clone(), at as u32, length as u32);
        let committed = shift.filter(|(edited, end, ..)| *edited == index && at >= *end).map_or(at, |(_, _, added, removed)| at + removed - added);
        probe = Some((story.id.clone(), story.content.char_indices().nth(committed).map_or(story.content.len(), |(byte, _)| byte)));
        place_of(document, &story.id)
    });
    let mut notice = match chosen {
        Some(chosen) => say(locale, format!("Match {} of {}.", chosen + 1, hits.len()), format!("Treffer {} von {}.", chosen + 1, hits.len())),
        None => {
            (state.story_id, state.at, state.length) = (String::new(), 0, 0);
            say(locale, format!("No match for “{}”.", state.query), format!("Kein Treffer für „{}“.", state.query))
        }
    };
    if kept {
        notice = format!("{} {notice}", say(locale, "This story is locked.".into(), "Dieser Textfluss ist gesperrt.".into()));
    }
    Ok(FindStep { mutations, state, target, probe, notice })
}

/// 📤️ The emit of one step: its document edit, the remembered search, the selected frame and the spoken result.
pub fn publish(step: &FindStep) -> Emit<LayoutMutation, LayoutConfigMutation> {
    let mut emit = Emit::mutations(step.mutations.clone());
    emit.config_mutations.push(LayoutConfigMutation::SetFind { find: semio_framework_pack_json::to_json_string(&step.state) });
    emit.effects.extend(step.target.as_ref().map(|target| crate::layout_select_effect(std::slice::from_ref(&target.frame_id), "replace")));
    emit.effects.push(semio_framework::kernel::Effect::Notify { message: step.notice.clone() });
    emit
}

/// 📍️ Moves the step's target to the frame that holds the match; a match in overflow text stays at the first frame of its
/// story and says so.
pub fn located(step: &mut FindStep, document: &LayoutSnapshot, holding: Option<&FrameHolding>, locale: Locale) {
    match holding.and_then(|holding| document.pages.get(holding.page_index).map(|page| FindPlace { page_id: page.id.clone(), frame_id: holding.frame_id.clone(), area: holding.area })) {
        Some(place) => step.target = Some(place),
        None => step.notice = format!("{} {}", step.notice, say(locale, "It is in overflow text no frame shows.".into(), "Er steht im Übersatz, den kein Rahmen zeigt.".into())),
    }
}

/// 🪟️ One mutation per mounted Blueprint window: it shows the match's page and brings its area into view, never closer than
/// half the page.
pub fn framed(target: &FindPlace, document: &LayoutSnapshot, view: &ViewModel, revision: u32) -> Vec<WindowConfigMutation> {
    let Some(page) = document.pages.iter().find(|page| page.id == target.page_id) else { return Vec::new() };
    let [x, y, width, height] = target.area;
    let [shown_width, shown_height] = [width.max(page.width * 0.5), height.max(page.height * 0.5)];
    let around = [x + (width - shown_width) * 0.5, y + (height - shown_height) * 0.5, shown_width, shown_height];
    let patch = LayoutWindowConfigPatch { active_page_id: Some(page.id.clone()), framing: Some(LayoutFraming::request(around, PADDING, revision)), ..Default::default() };
    view.window_instances.iter().filter(|window| window.window_kind_id == LAYOUT_PLAY_WINDOW_BLUEPRINT).map(|window| WindowConfigMutation::of::<LayoutBlueprintWindowConfigOwner>(&window.id, LayoutWindowConfigMutation::Update { patch: patch.clone() })).collect()
}

fn publication(request: FindRequest<'_>, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Ok(publish(&run(request, doc.snapshot, cfg.snapshot.find_state().as_ref(), Locale::En)?))
}

pub fn find_next(payload: &FindNext, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    publication(payload.request(), doc, cfg)
}

pub fn find_previous(payload: &FindPrevious, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    publication(payload.request(), doc, cfg)
}

pub fn replace_text(payload: &ReplaceText, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    publication(payload.request(), doc, cfg)
}

pub fn replace_all_text(payload: &ReplaceAllText, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    publication(payload.request(), doc, cfg)
}

pub fn set_find(payload: &SetFind, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    if let Some(request) = payload.request() {
        return publication(request, doc, cfg);
    }
    let mut state = cfg.snapshot.find_state().unwrap_or_default();
    let on = payload.value == "true";
    match payload.field.as_str() {
        "query" => state.query.clear(),
        "replacement" => state.replacement.clone_from(&payload.value),
        "matchCase" => state.match_case = on,
        "wholeWord" => state.whole_word = on,
        _ => return Err(FIND_FIELD_UNKNOWN.fault()),
    }
    Ok(Emit::config(vec![LayoutConfigMutation::SetFind { find: semio_framework_pack_json::to_json_string(&state) }]))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
