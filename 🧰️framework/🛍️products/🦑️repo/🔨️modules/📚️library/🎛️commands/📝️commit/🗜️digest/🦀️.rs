//! 🗜️ The bounded digest of a staged index: one tally, a weighted folder tree and the excerpt picks, whose size depends on the row and excerpt budgets and never on the diff.

use std::collections::BTreeMap;

const TICKETS_DIR: &str = "\u{1F3AB}\u{FE0F}tickets/";
const SCHEMA_DIR: &str = "\u{1F9EC}\u{FE0F}schema/";
const GENERATED_DIR: &str = "\u{1F5D1}\u{FE0F}generated/";
const GUIDE_FILES: [&str; 4] = ["SKILL.md", "AGENTS.md", "README.md", "CLAUDE.md"];
const LOCK_SUFFIXES: [&str; 4] = [".lock", ".lockb", "lock.json", "lock.yaml"];

/// ✂️ Above this many changed lines a file is a dump, not an excerpt.
pub const EXCERPT_CHURN_LIMIT: i64 = 400;

/// 🧾️ One staged path: its status letter, its line counters and whether git saw binary content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub status: char,
    pub path: String,
    pub added: i64,
    pub removed: i64,
    pub binary: bool,
}

/// 📊️ Counters of a set of changes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    pub files: i64,
    pub added: i64,
    pub removed: i64,
    pub created: i64,
    pub modified: i64,
    pub deleted: i64,
}

impl Tally {
    fn count(&mut self, change: &Change) {
        self.files += 1;
        self.added += change.added;
        self.removed += change.removed;
        match change.status {
            'A' => self.created += 1,
            'D' => self.deleted += 1,
            _ => self.modified += 1,
        }
    }

    /// ⚖️ How much a folder weighs when the tree decides what to open: files plus changed lines.
    pub fn weight(&self) -> i64 {
        self.files + self.added + self.removed
    }
}

/// ➕️ The tally of all changes.
pub fn tally(changes: &[Change]) -> Tally {
    changes.iter().fold(Tally::default(), |mut tally, change| {
        tally.count(change);
        tally
    })
}

/// 🌳️ One digest row: a file, or a folder that stays closed, with the tally beneath it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub path: String,
    pub folder: bool,
    pub tally: Tally,
}

#[derive(Default)]
struct Node {
    tally: Tally,
    children: BTreeMap<String, Node>,
}

/// 🌳️ Opens the heaviest folders first while the rows fit the limit; ties open the smaller path first, rows come sorted by path.
pub fn tree_rows(changes: &[Change], limit: usize) -> Vec<Row> {
    let mut root = Node::default();
    for change in changes {
        let mut node = &mut root;
        for segment in change.path.split('/') {
            node = node.children.entry(segment.to_owned()).or_default();
            node.tally.count(change);
        }
    }
    let mut open: Vec<(String, &Node)> = root.children.iter().map(|(name, node)| (name.clone(), node)).collect();
    loop {
        let mut folders: Vec<usize> = (0..open.len()).filter(|index| !open[*index].1.children.is_empty()).collect();
        folders.sort_by(|a, b| open[*b].1.tally.weight().cmp(&open[*a].1.tally.weight()).then_with(|| open[*a].0.cmp(&open[*b].0)));
        let Some(index) = folders.into_iter().find(|index| open.len() - 1 + open[*index].1.children.len() <= limit) else { break };
        let (path, node) = open.remove(index);
        open.extend(node.children.iter().map(|(name, child)| (format!("{path}/{name}"), child)));
    }
    open.sort_by(|a, b| a.0.cmp(&b.0));
    open.into_iter().map(|(path, node)| Row { path, folder: !node.children.is_empty(), tally: node.tally }).collect()
}

/// 🖌️ Renders a tally as `×files +added -removed` with the nonzero `A`, `M` and `D` counts.
pub fn render_tally(tally: &Tally) -> String {
    let mut text = format!("\u{D7}{} +{} -{}", tally.files, tally.added, tally.removed);
    for (letter, count) in [('A', tally.created), ('M', tally.modified), ('D', tally.deleted)] {
        if count > 0 { text.push_str(&format!(" {letter}{count}")); }
    }
    text
}

/// 🖌️ Renders a row as its path, a trailing `/` for a folder, and its tally.
pub fn render_row(row: &Row) -> String {
    format!("{}{}  {}", row.path, if row.folder { "/" } else { "" }, render_tally(&row.tally))
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn parent(path: &str) -> &str {
    path.rfind('/').map_or("", |index| &path[..index])
}

/// 🏅️ The excerpt class of a change: plans, ticket notes, guides, schemas, then focused edits; none for deletions, binaries, lockfiles, generated output and dumps.
pub fn excerpt_class(change: &Change) -> Option<u8> {
    let churn = change.added + change.removed;
    let path = change.path.as_str();
    if change.status == 'D' || change.binary || churn == 0 || path.contains(GENERATED_DIR) || LOCK_SUFFIXES.iter().any(|suffix| path.ends_with(suffix)) { return None; }
    if path.contains(TICKETS_DIR) && path.ends_with(".plan.md") { return Some(0); }
    if path.contains(TICKETS_DIR) && path.ends_with(".md") { return Some(1); }
    if GUIDE_FILES.contains(&basename(path)) || path.ends_with(".feature") { return Some(2); }
    if path.contains(SCHEMA_DIR) { return Some(3); }
    (churn <= EXCERPT_CHURN_LIMIT).then_some(4)
}

fn group(path: &str, class: u8) -> String {
    if class <= 2 { return parent(path).to_owned(); }
    let segments: Vec<&str> = parent(path).split('/').collect();
    segments[..segments.len().min(4)].join("/")
}

/// 🎯️ The paths worth an excerpt, at most `max`: by class, then most changed lines, then path; one per class and folder group so the picks spread over the tree.
pub fn excerpt_picks(changes: &[Change], max: usize) -> Vec<String> {
    let mut ranked: Vec<(u8, &Change)> = changes.iter().filter_map(|change| excerpt_class(change).map(|class| (class, change))).collect();
    ranked.sort_by(|(ca, a), (cb, b)| ca.cmp(cb).then_with(|| (b.added + b.removed).cmp(&(a.added + a.removed))).then_with(|| a.path.cmp(&b.path)));
    let mut groups: std::collections::HashSet<(u8, String)> = std::collections::HashSet::new();
    ranked.into_iter().filter(|(class, change)| groups.insert((*class, group(&change.path, *class)))).map(|(_, change)| change.path.clone()).take(max).collect()
}

/// ✂️ Cuts a patch to at most `bytes` at a line end and answers the kept text and how many lines were dropped.
pub fn clip(patch: &str, bytes: usize) -> (&str, usize) {
    if patch.len() <= bytes { return (patch, 0); }
    let end = (0..=bytes).rev().find(|index| patch.is_char_boundary(*index)).unwrap_or(0);
    let cut = patch[..end].rfind('\n').map_or(0, |index| index + 1);
    (&patch[..cut], patch[cut..].lines().count())
}

/// 🧩️ Parses `git diff --raw --numstat -z --no-renames`: raw records give the status, numstat records the counters.
pub fn parse_raw_numstat(raw: &[u8]) -> Vec<Change> {
    let text = String::from_utf8_lossy(raw);
    let mut fields = text.split('\0');
    let mut status: BTreeMap<String, char> = BTreeMap::new();
    let mut changes = Vec::new();
    while let Some(field) = fields.next() {
        if field.is_empty() { continue; }
        if field.starts_with(':') {
            let letter = field.rsplit(' ').next().and_then(|code| code.chars().next()).unwrap_or('M');
            if let Some(path) = fields.next() { status.insert(path.to_owned(), letter); }
            continue;
        }
        let mut parts = field.splitn(3, '\t');
        let (Some(added), Some(removed), Some(path)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let binary = added == "-" && removed == "-";
        changes.push(Change { status: status.get(path).copied().unwrap_or('M'), path: path.to_owned(), added: added.parse().unwrap_or(0), removed: removed.parse().unwrap_or(0), binary });
    }
    changes
}
