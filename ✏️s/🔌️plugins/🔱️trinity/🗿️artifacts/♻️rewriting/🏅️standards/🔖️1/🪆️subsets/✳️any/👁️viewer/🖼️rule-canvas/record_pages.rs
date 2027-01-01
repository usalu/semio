#[derive(Clone, Copy, Default)]
pub(super) struct RecordWeight {
    pub items: usize,
    pub entity_id_bytes: usize,
    pub payload_bytes: usize,
}

impl RecordWeight {
    fn append(self, next: Self, separated: bool, limits: Self) -> Option<Self> {
        let total = Self {
            items: self.items.checked_add(next.items)?,
            entity_id_bytes: self.entity_id_bytes.checked_add(next.entity_id_bytes)?,
            payload_bytes: self.payload_bytes.checked_add(next.payload_bytes)?.checked_add(usize::from(separated))?,
        };
        (total.items <= limits.items && total.entity_id_bytes <= limits.entity_id_bytes && total.payload_bytes <= limits.payload_bytes).then_some(total)
    }
}

#[derive(Clone, Copy)]
pub(super) struct WeightedEdge {
    pub source: usize,
    pub target: usize,
    pub weight: RecordWeight,
}

#[derive(Default)]
struct Page {
    nodes: Vec<usize>,
    edges: Vec<usize>,
    weight: RecordWeight,
}

impl Page {
    fn is_empty(&self) -> bool { self.nodes.is_empty() && self.edges.is_empty() }

    fn push_node(&mut self, index: usize, node: RecordWeight, limits: RecordWeight, membership: &mut [usize], page: usize) -> bool {
        let Some(weight) = self.weight.append(node, !self.nodes.is_empty(), limits) else { return false; };
        self.weight = weight;
        membership[index] = page;
        self.nodes.push(index);
        true
    }

    fn push_edge(&mut self, index: usize, edge: WeightedEdge, nodes: &[Option<RecordWeight>], limits: RecordWeight, membership: &mut [usize], page: usize) -> Option<()> {
        let needed = [
            (*membership.get(edge.source)? != page).then_some(edge.source),
            (edge.target != edge.source && *membership.get(edge.target)? != page).then_some(edge.target),
        ];
        let mut weight = self.weight;
        for (index, node) in needed.into_iter().flatten().enumerate() {
            weight = weight.append(nodes.get(node).copied().flatten()?, !self.nodes.is_empty() || index > 0, limits)?;
        }
        self.weight = weight.append(edge.weight, !self.edges.is_empty(), limits)?;
        for node in needed.into_iter().flatten() {
            membership[node] = page;
            self.nodes.push(node);
        }
        self.edges.push(index);
        Some(())
    }
}

pub(super) struct RecordPage {
    pub nodes: Vec<usize>,
    pub edges: Vec<usize>,
    pub index: usize,
    pub pages: usize,
    pub unavailable_nodes: usize,
    pub unavailable_edges: usize,
}

#[derive(Default)]
struct Pages {
    current: Page,
    chosen: Page,
    count: usize,
    unavailable_nodes: usize,
    unavailable_edges: usize,
}

impl Pages {
    fn commit(&mut self, requested: usize) {
        if self.current.is_empty() { return; }
        let current = std::mem::take(&mut self.current);
        if self.count <= requested { self.chosen = current; }
        self.count += 1;
    }
}

/// 📚️ Assigns each node and edge to a deterministic bounded page and repeats only the node endpoints a page needs. A node's last one-based page number tracks membership; zero means it has never been admitted.
pub(super) fn plan_record_page(nodes: &[Option<RecordWeight>], edges: &[Option<WeightedEdge>], limits: RecordWeight, requested: usize) -> RecordPage {
    let mut pages = Pages::default();
    let mut membership = vec![0; nodes.len()];
    for (index, edge) in edges.iter().copied().enumerate() {
        let Some(edge) = edge else { pages.unavailable_edges += 1; continue; };
        if pages.current.push_edge(index, edge, nodes, limits, &mut membership, pages.count + 1).is_none() {
            let mut next = Page::default();
            if next.push_edge(index, edge, nodes, limits, &mut membership, pages.count + 2).is_none() {
                pages.unavailable_edges += 1;
                continue;
            }
            pages.commit(requested);
            pages.current = next;
        }
    }
    for (index, weight) in nodes.iter().copied().enumerate() {
        if membership[index] != 0 { continue; }
        let Some(weight) = weight else { pages.unavailable_nodes += 1; continue; };
        if pages.current.push_node(index, weight, limits, &mut membership, pages.count + 1) { continue; }
        let mut next = Page::default();
        if next.push_node(index, weight, limits, &mut membership, pages.count + 2) {
            pages.commit(requested);
            pages.current = next;
        } else {
            pages.unavailable_nodes += 1;
        }
    }
    pages.commit(requested);
    pages.chosen.nodes.sort_unstable();
    RecordPage {
        nodes: pages.chosen.nodes,
        edges: pages.chosen.edges,
        index: requested.min(pages.count.saturating_sub(1)),
        pages: pages.count.max(1),
        unavailable_nodes: pages.unavailable_nodes,
        unavailable_edges: pages.unavailable_edges,
    }
}
