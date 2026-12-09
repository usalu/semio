//! 🪞️ The persisted read model of the ticket listing: one record per dated day folder holding the listing summaries and
//! the stamps (kind, modification time, size) of every folder and document the day's listing read, so a warm listing
//! stats the stamps, reads nothing it already knows and rescans only the days whose stamps moved. Lifecycle events
//! refresh the day they touch. The model is a projection of [`TicketService::list`]: a summary holds exactly the fields a
//! light listing selection needs and the listing it answers is element for element the one a full read answers.
//!
//! @see ../🧬️schema/🔣️.json (`ListingIndex`)

use super::*;

const VERSION: u64 = 2;

type Stamp = (u8, u64, u64);

/// 🧾️ What a listing shows of one ticket, with the prompt already resolved the way the listing resolves it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Summary {
    slug: String,
    title: String,
    status: TicketStatus,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    emoji: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    goal: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    parent: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    prompt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    interactions: Option<Box<serde_json::value::RawValue>>,
}

/// 🏷️ One folder the listing of a day read, with the stamp of its ticket document when it holds one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Node {
    path: String,
    dir: Stamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    doc: Option<Stamp>,
}

/// 🗓️ The listing of one day with the stamps that prove it.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Day {
    date: [i64; 3],
    dir: Stamp,
    nodes: Vec<Node>,
    tickets: Vec<Summary>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Document {
    version: u64,
    days: Vec<Day>,
}

type Days = BTreeMap<[i64; 3], Day>;

fn kind_code(kind: NodeKind) -> u8 {
    match kind {
        NodeKind::File => 1,
        NodeKind::Directory => 2,
        NodeKind::Symlink => 3,
    }
}

impl<'a, S: TicketStore, T: IssueTracker, C: Clock, E: EventSink> TicketService<'a, S, T, C, E> {
    fn stamp(&self, path: &str) -> Option<Stamp> {
        let metadata = self.store.metadata(path)?;
        Some((kind_code(metadata.kind), metadata.modified, if metadata.kind == NodeKind::File { metadata.size } else { 0 }))
    }

    fn load_index(&self, cache: &str) -> Days {
        let document = self.store.read(cache).ok().and_then(|text| serde_json::from_str::<Document>(&text).ok()).filter(|document| document.version == VERSION);
        document.into_iter().flat_map(|document| document.days).map(|day| (day.date, day)).collect()
    }

    fn save_index(&self, cache: &str, days: &Days) {
        let document = Document { version: VERSION, days: days.values().cloned().collect() };
        let Ok(text) = serde_json::to_string(&document) else { return };
        let staged = format!("{cache}.{}.tmp", std::process::id());
        if self.store.write(&staged, &text).is_err() { return; }
        if self.store.rename(&staged, cache).is_err() && (self.store.remove_file(cache).is_err() || self.store.rename(&staged, cache).is_err()) {
            let _ = self.store.remove_file(&staged);
        }
    }

    fn node_current(&self, base: &str, node: &Node) -> bool {
        let folder = TicketLayout::ticket_dir_in(base, &node.path);
        self.stamp(&folder) == Some(node.dir) && self.stamp(&TicketLayout::document_path_in(&folder)) == node.doc
    }

    fn day_current(&self, day: &Day, path: &str, permit: &impl Fn() -> bool) -> bool {
        self.stamp(path) == Some(day.dir) && day.nodes.iter().all(|node| permit() && self.node_current(path, node))
    }

    fn walk_nodes(&self, parent: &TicketId, directory_root: &str, directory: &str, in_ticket: bool, nodes: &mut Vec<Node>) {
        let Ok(entries) = self.store.entries(directory) else { return };
        for entry in entries {
            if entry.kind != NodeKind::Directory || !visible_ticket_segment(&entry.name) { continue; }
            let id = TicketId::new(parent.year, parent.month, parent.day, join_path(&parent.slug, &entry.name));
            if drafts::owned_ticket_path(&self.layout, &id).is_err() { continue; }
            let folder = TicketLayout::ticket_dir_in(directory_root, &id.slug);
            let document = self.stamp(&TicketLayout::document_path_in(&folder));
            if document.is_some_and(|stamp| stamp.0 != kind_code(NodeKind::File)) || (in_ticket && document.is_none()) { continue; }
            let Some(dir) = self.stamp(&folder) else { continue };
            nodes.push(Node { path: id.slug.clone(), dir, doc: document });
            self.walk_nodes(&id, directory_root, &folder, document.is_some(), nodes);
        }
    }

    fn summarize(ticket: Ticket) -> Summary {
        let prompt = if ticket.description.is_empty() { ticket.interactions.first().map(|value| value.prompt.clone()).unwrap_or_default() } else { ticket.description };
        Summary { slug: ticket.slug, title: ticket.title, status: ticket.status, emoji: ticket.emoji, goal: ticket.goal, parent: ticket.parent, prompt, interactions: (!ticket.interactions.is_empty()).then(|| serde_json::to_string(&ticket.interactions).ok().and_then(|text| serde_json::value::RawValue::from_string(text).ok())).flatten() }
    }

    fn lightweight(date: [i64; 3], base: &str, summary: &Summary, detailed: bool) -> Ticket {
        let folder = TicketLayout::ticket_dir_in(base, &summary.slug);
        Ticket {
            year: date[0], month: date[1], day: date[2], slug: summary.slug.clone(), title: summary.title.clone(), emoji: summary.emoji.clone(), status: summary.status,
            description: summary.prompt.clone(), summary: String::new(), management: None, goal: summary.goal.clone(), parent: summary.parent.clone(), plan: None,
            sessions: Vec::new(), interactions: if detailed { summary.interactions.as_ref().and_then(|raw| serde_json::from_str::<Vec<Interaction>>(raw.get()).ok()).unwrap_or_default() } else { Vec::new() }, agents: Vec::new(),
            json_path: TicketLayout::document_path_in(&folder), important_path: TicketLayout::important_path_in(&folder), folder_path: folder,
        }
    }

    fn scan_day(&self, date: [i64; 3], path: &str, permit: &impl Fn() -> bool) -> Option<Day> {
        let dir = self.stamp(path)?;
        let root = TicketId::new(date[0], date[1], date[2], "");
        let mut nodes = Vec::new();
        self.walk_nodes(&root, path, path, false, &mut nodes);
        let tickets = self.read_visible_day(&root, path, &|_| true, permit)?.into_iter().map(Self::summarize).collect();
        Some(Day { date, dir, nodes, tickets })
    }

    fn listed_days(&self, year: Option<i64>, month: Option<i64>, day: Option<i64>) -> Vec<([i64; 3], String)> {
        let mut days = Vec::new();
        self.visit_ticket_days(year, month, day, false, |y, m, d, path| {
            days.push(([y, m, d], path.to_owned()));
            None::<()>
        });
        days
    }

    fn resolve_serial(&self, days: &[([i64; 3], String)], cached: &Days, permit: &impl Fn() -> bool) -> Option<Vec<Option<Day>>> {
        days.iter().map(|(date, path)| {
            if !permit() { return None; }
            match cached.get(date) {
                Some(known) if self.day_current(known, path, permit) => Some(None),
                _ => Some(self.scan_day(*date, path, permit)),
            }
        }).collect::<Option<Vec<_>>>().filter(|_| permit())
    }

    fn finish(&self, cache: &str, mut cached: Days, days: Vec<([i64; 3], String)>, resolved: Vec<Option<Day>>, whole: bool, detailed: bool, matches: impl Fn(&str) -> bool) -> Vec<Ticket> {
        let mut changed = false;
        let mut listed = Vec::new();
        for ((date, _), fresh) in days.iter().zip(resolved) {
            if let Some(day) = fresh {
                changed = true;
                cached.insert(*date, day);
            }
            let Some(day) = cached.get(date) else { continue };
            let base = self.layout.day_dir(date[0], date[1], date[2]);
            listed.extend(day.tickets.iter().filter(|summary| matches(&summary.slug)).map(|summary| Self::lightweight(*date, &base, summary, detailed)));
        }
        if whole {
            let before = cached.len();
            cached.retain(|date, _| days.iter().any(|(known, _)| known == date));
            changed |= cached.len() != before;
        }
        if changed { self.save_index(cache, &cached); }
        listed
    }

    /// 🔭️ The listing summaries of the matching tickets, in listing order, answered from the persisted model after one stamp check per folder.
    pub fn summaries_while(&self, cache: &str, year: Option<i64>, month: Option<i64>, day: Option<i64>, matches: impl Fn(&str) -> bool, permit: impl Fn() -> bool) -> Option<Vec<Ticket>> {
        if !permit() { return None; }
        let (cached, days) = (self.load_index(cache), self.listed_days(year, month, day));
        let resolved = self.resolve_serial(&days, &cached, &permit)?;
        Some(self.finish(cache, cached, days, resolved, year.is_none() && month.is_none() && day.is_none(), false, matches))
    }

    /// 🗨️ The serial reader of [`Self::interactions_parallel_while`].
    pub fn interactions_while(&self, cache: &str, permit: impl Fn() -> bool) -> Option<Vec<Ticket>> {
        if !permit() { return None; }
        let (cached, days) = (self.load_index(cache), self.listed_days(None, None, None));
        let resolved = self.resolve_serial(&days, &cached, &permit)?;
        Some(self.finish(cache, cached, days, resolved, true, true, |_| true))
    }

    /// 🧶️ The same summaries with the stamp checks and day rescans spread over a few readers.
    pub fn summaries_parallel_while(&self, cache: &str, year: Option<i64>, month: Option<i64>, day: Option<i64>, matches: impl Fn(&str) -> bool, permit: impl Fn() -> bool + Sync) -> Option<Vec<Ticket>>
    where S: Sync, T: Sync, C: Sync, E: Sync {
        self.listing_parallel_while(cache, year, month, day, false, matches, permit)
    }

    /// 🗨️ Every ticket of the whole listing with the interactions it recorded, answered from the same persisted model, so listing the interactions of all tickets reads no document it already knows.
    pub fn interactions_parallel_while(&self, cache: &str, permit: impl Fn() -> bool + Sync) -> Option<Vec<Ticket>>
    where S: Sync, T: Sync, C: Sync, E: Sync {
        self.listing_parallel_while(cache, None, None, None, true, |_| true, permit)
    }

    fn listing_parallel_while(&self, cache: &str, year: Option<i64>, month: Option<i64>, day: Option<i64>, detailed: bool, matches: impl Fn(&str) -> bool, permit: impl Fn() -> bool + Sync) -> Option<Vec<Ticket>>
    where S: Sync, T: Sync, C: Sync, E: Sync {
        use std::sync::atomic::{AtomicUsize, Ordering};
        if !permit() { return None; }
        let (cached, days) = (self.load_index(cache), self.listed_days(year, month, day));
        let workers = std::thread::available_parallelism().map_or(1, usize::from).min(4).min(days.len());
        let whole = year.is_none() && month.is_none() && day.is_none();
        if workers < 2 {
            let resolved = self.resolve_serial(&days, &cached, &permit)?;
            return Some(self.finish(cache, cached, days, resolved, whole, detailed, matches));
        }
        let cursor = AtomicUsize::new(0);
        let mut batches = std::thread::scope(|scope| {
            let tasks: Vec<_> = (0..workers).filter_map(|_| std::thread::Builder::new().spawn_scoped(scope, || {
                let mut done = Vec::new();
                loop {
                    let index = cursor.fetch_add(1, Ordering::Relaxed);
                    let Some((date, path)) = days.get(index) else { break };
                    if !permit() { return None; }
                    let fresh = match cached.get(date) {
                        Some(known) if self.day_current(known, path, &permit) => None,
                        _ => self.scan_day(*date, path, &permit),
                    };
                    done.push((index, fresh));
                }
                Some(done)
            }).ok()).collect();
            let mut completed = Vec::new();
            for task in tasks { completed.extend(task.join().expect("ticket index reader panicked")?); }
            Some(completed)
        })?;
        if !permit() || (batches.len() != days.len() && !days.is_empty()) { return None; }
        batches.sort_unstable_by_key(|(index, _)| *index);
        let resolved = batches.into_iter().map(|(_, fresh)| fresh).collect();
        Some(self.finish(cache, cached, days, resolved, whole, detailed, matches))
    }

    /// 🏷️ Finds the newest ticket with an exact slug or leaf name through the persisted model, reading only the document it returns.
    pub fn find_by_slug_indexed(&self, cache: &str, slug: &str) -> TicketResult<Ticket> {
        let wanted = |candidate: &str| candidate == slug || (!slug.contains('/') && base_name(candidate) == slug);
        let Some(listed) = self.summaries_while(cache, None, None, None, wanted, || true) else { return self.find_by_slug(slug) };
        let newest = listed.iter().map(|ticket| [ticket.year, ticket.month, ticket.day]).max();
        let mut candidates: Vec<_> = listed.into_iter().filter(|ticket| Some([ticket.year, ticket.month, ticket.day]) == newest).collect();
        candidates.sort_unstable_by(|left, right| left.slug.cmp(&right.slug));
        candidates.into_iter().rev().find_map(|ticket| self.read(&TicketId::new(ticket.year, ticket.month, ticket.day, ticket.slug)).ok())
            .ok_or_else(|| TicketError::not_found(format!("ticket not found: {slug}")))
    }

    pub(super) fn refresh_index(&self, id: &TicketId) {
        let Some(cache) = self.index.as_deref() else { return };
        let (mut days, date) = (self.load_index(cache), [id.year, id.month, id.day]);
        match self.scan_day(date, &self.layout.day_dir(id.year, id.month, id.day), &|| true) {
            Some(day) => { days.insert(date, day); }
            None => { days.remove(&date); }
        }
        self.save_index(cache, &days);
    }
}
