//! 🧹️ Sorting, filtering and search: deterministic child order, kind filtering and the in-memory fuzzy search.
//!
//! Holds the `🔀️Sorting`, `🧹️Filtering`, `🔎️Search` regions of the crate root; the root re-exports its items.

use super::*;

//#region 🔀️Sorting

/// 📶️ Sorts every child list: folders before everything else, then by label, recursively.
pub fn sort_tree_children(node: &mut TreeNode) {
    if let Some(children) = node.children.as_mut() {
        children.sort_by(|left, right| {
            if left.kind != right.kind {
                let left_folder = left.kind == TreeNodeKind::Folder;
                let right_folder = right.kind == TreeNodeKind::Folder;
                if left_folder != right_folder {
                    return if left_folder { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater };
                }
            }
            left.label.cmp(&right.label)
        });
        for child in children.iter_mut() {
            sort_tree_children(child);
        }
    }
}

//#endregion 🔀️Sorting

//#region 🧹️Filtering

/// 🔍️ Filters a monorepo tree, keeping its structure and collapsing hidden entity levels.
pub fn filter_monorepo_tree(root: TreeNode, filter: Option<&TreeFilter>) -> TreeNode {
    let Some(filter) = filter else { return root };
    let Some(mut filtered) = filter_node(root, filter) else {
        let mut empty = tree_node(TreeNodeKind::Category, "", ".", "");
        empty.children = Some(Vec::new());
        return empty;
    };
    if filter.has_only_kinds() || filter.exclude_kinds.as_ref().is_some_and(|kinds| !kinds.is_empty()) {
        collapse_filtered_kinds(&mut filtered, filter);
    }
    filtered
}

/// 🌳️ Keeps a node when it survives every criterion, otherwise keeps only its surviving subtree.
fn filter_node(mut node: TreeNode, filter: &TreeFilter) -> Option<TreeNode> {
    let hidden = node.kind != TreeNodeKind::Category && !filter.is_kind_visible(node.kind);
    if node.kind != TreeNodeKind::Category && !hidden
        && (!filter.matches_sub_kind(node.kind, &node.sub_kind)
            || node.year > 0 && !filter.matches_date(node.year, node.month, node.day)
            || !node.status.is_empty() && !filter.matches_status(&node.status)
            || !node.contributor.is_empty() && !filter.matches_contributor(&node.contributor)) {
        return None;
    }
    let kept: Vec<_> = node.children.take().unwrap_or_default().into_iter().filter_map(|child| filter_node(child, filter)).collect();
    if kept.is_empty() && (hidden || node.kind == TreeNodeKind::Category) { return None; }
    node.children = (!kept.is_empty()).then_some(kept);
    Some(node)
}

/// 🏷️ Lifts the children of every hidden entity node into its parent, depth first.
pub fn collapse_filtered_kinds(node: &mut TreeNode, filter: &TreeFilter) {
    let Some(children) = node.children.take() else { return };
    let mut result: Vec<TreeNode> = Vec::new();
    for mut child in children {
        collapse_filtered_kinds(&mut child, filter);
        if child.kind != TreeNodeKind::Category && !filter.is_kind_visible(child.kind) {
            result.extend(child.children.take().unwrap_or_default());
        } else {
            result.push(child);
        }
    }
    node.children = Some(result);
}

//#endregion 🧹️Filtering

//#region 🔎️Search

/// 🔤️ Flattens a node's data map into the searchable text the Go twin builds.
pub fn serialize_tree_node_data(data: Option<&BTreeMap<String, Value>>) -> String {
    let mut text = String::new();
    append_search_data(&mut text, data);
    text
}

fn append_search_value(text: &mut String, value: &Value) {
    use std::fmt::Write;
    match value {
        Value::String(raw) => text.push_str(raw),
        value => write!(text, "{value}").expect("writing JSON to a String"),
    }
}

fn append_search_data(text: &mut String, data: Option<&BTreeMap<String, Value>>) {
    let Some(data) = data else { return };
    for (index, value) in data.values().enumerate() {
        if index != 0 { text.push(' '); }
        match value {
            Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    if index != 0 { text.push(' '); }
                    append_search_value(text, item);
                }
            }
            value => append_search_value(text, value),
        }
    }
}

/// 📄️ Builds the search document of one node, including its non-category children.
pub fn build_search_document_text(node: &TreeNode) -> String {
    let mut text = node.label.clone();
    for field in [node.id.as_str(), &node.sub_kind, &node.description, &node.uri, &node.status, &node.contributor, node.kind.as_str()] {
        text.push(' ');
        text.push_str(field);
    }
    text.push(' ');
    append_search_data(&mut text, node.data.as_ref());
    for child in children_of(node) {
        if child.kind == TreeNodeKind::Category { continue; }
        for field in [&child.label, &child.id, &child.description] {
            text.push(' ');
            text.push_str(field);
        }
        text.push(' ');
        append_search_data(&mut text, child.data.as_ref());
    }
    text
}

/// 🔶️ The Levenshtein distance between two byte strings.
pub fn levenshtein(left: &str, right: &str) -> usize {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.is_empty() {
        return right.len();
    }
    if right.is_empty() {
        return left.len();
    }
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    let mut current: Vec<usize> = vec![0; right.len() + 1];
    for row in 1..=left.len() {
        current[0] = row;
        for column in 1..=right.len() {
            let cost = usize::from(left[row - 1] != right[column - 1]);
            current[column] = (current[column - 1] + 1).min(previous[column] + 1).min(previous[column - 1] + cost);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[right.len()]
}

/// 📏️ Tests the tree search threshold using only diagonals reachable in one or two edits.
fn within_search_distance(left: &str, right: &str, limit: usize) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len().abs_diff(right.len()) > limit { return false; }
    let outside = (limit + 1) as u8;
    let mut previous = [outside; 7];
    for column in 0..=right.len().min(limit) {
        previous[1 + limit + column] = column as u8;
    }
    for (offset, &byte) in left.iter().enumerate() {
        let row = offset + 1;
        let mut current = [outside; 7];
        let mut reachable = false;
        for column in row.saturating_sub(limit)..=right.len().min(row + limit) {
            let diagonal = column + limit + 1 - row;
            current[diagonal] = if column == 0 { row as u8 } else {
                (previous[diagonal] + u8::from(byte != right[column - 1]))
                    .min(previous[diagonal + 1] + 1)
                    .min(current[diagonal - 1] + 1)
                    .min(outside)
            };
            reachable |= current[diagonal] < outside;
        }
        if !reachable { return false; }
        previous = current;
    }
    previous[right.len() + limit + 1 - left.len()] < outside
}

/// 🔍️ Query fragments that must survive a match within the edit threshold.
struct SearchTerm<'a> {
    text: &'a str,
    limit: usize,
    anchors: Vec<&'a str>,
}

impl<'a> SearchTerm<'a> {
    fn new(text: &'a str) -> Self {
        let limit = if text.len() > 5 { 2 } else { 1 };
        let groups = limit + 1;
        let chars = text.chars().count();
        let mut anchors = Vec::new();
        if chars >= groups {
            let mut start = 0;
            for (index, (end, _)) in text.char_indices().enumerate() {
                if index == (anchors.len() + 1) * chars / groups {
                    anchors.push(&text[start..end]);
                    start = end;
                }
            }
            anchors.push(&text[start..]);
        }
        Self { text, limit, anchors }
    }

    fn possible_in(&self, value: &str) -> bool {
        self.anchors.is_empty() || self.anchors.iter().any(|anchor| value.contains(anchor))
    }

    fn matches(&self, text: &str) -> bool {
        let term = self.text;
        if text.contains(term) { return true; }
        if !self.possible_in(text) { return false; }
        for word in text.split_whitespace() {
            if word.len() + self.limit < term.len() || !self.possible_in(word) { continue; }
            if within_search_distance(word, term, self.limit) { return true; }
            if word.len() >= term.len() {
                let last = (word.len() - term.len() + self.limit).min(word.len() - 1);
                for start in 0..=last {
                    let end = (start + term.len() + self.limit).min(word.len());
                    if word.is_char_boundary(start) && word.is_char_boundary(end) && within_search_distance(&word[start..end], term, self.limit) {
                        return true;
                    }
                }
            }
        }
        false
    }
}

/// 🔹️ Whether a text contains a term literally or within the tolerated byte edit distance.
pub fn fuzzy_contains(text: &str, term: &str) -> bool {
    SearchTerm::new(term).matches(text)
}

/// 🔎️ Prunes a tree to the nodes whose search document matches every query term.
pub fn search_tree_in_memory(root: TreeNode, query: &str) -> TreeNode {
    let normalized = query.to_lowercase();
    let terms: Vec<_> = normalized.split_whitespace().map(SearchTerm::new).collect();
    if terms.is_empty() {
        return root;
    }
    let mut matched: BTreeSet<String> = BTreeSet::new();
    collect_matches(&root, &terms, &mut matched);
    if matched.is_empty() {
        let mut empty = tree_node(TreeNodeKind::Category, "", ".", "");
        empty.children = Some(Vec::new());
        return empty;
    }
    match prune_unmatched(root, &matched, false) {
        Some(pruned) => pruned,
        None => {
            let mut empty = tree_node(TreeNodeKind::Category, "", ".", "");
            empty.children = Some(Vec::new());
            empty
        }
    }
}

/// 🎯️ Records the document ids of every matching non-category node.
fn collect_matches(node: &TreeNode, terms: &[SearchTerm<'_>], matched: &mut BTreeSet<String>) {
    if node.kind != TreeNodeKind::Category {
        let document = build_search_document_text(node).to_lowercase();
        if terms.iter().all(|term| term.matches(&document)) {
            matched.insert(document_id(node));
        }
    }
    for child in children_of(node) {
        collect_matches(child, terms, matched);
    }
}

/// 🆔️ The id a node is matched under: its id, or its label when it has none.
fn document_id(node: &TreeNode) -> String {
    if node.id.is_empty() {
        node.label.clone()
    } else {
        node.id.clone()
    }
}

/// ✂️ Keeps every matched node, its ancestors and, once matched, its whole subtree.
fn prune_unmatched(mut node: TreeNode, matched: &BTreeSet<String>, ancestor_matched: bool) -> Option<TreeNode> {
    let self_matched = matched.contains(&document_id(&node));
    let keep_descendants = ancestor_matched || self_matched;
    let kept: Vec<TreeNode> = node.children.take().unwrap_or_default().into_iter().filter_map(|child| prune_unmatched(child, matched, keep_descendants)).collect();
    if keep_descendants || !kept.is_empty() || node.kind == TreeNodeKind::Category {
        if node.kind == TreeNodeKind::Category && kept.is_empty() && !self_matched && !ancestor_matched {
            return None;
        }
        node.children = (!kept.is_empty()).then_some(kept);
        return Some(node);
    }
    None
}

//#endregion 🔎️Search
