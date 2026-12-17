#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelEntry { Desktop(u8), Mobile }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelFacts {
    pub freshness: [u64; 2],
    pub entry: PanelEntry,
    pub owner: u64,
    pub selected_leaf: u64,
    pub content: [u32; 4],
    pub visible: bool,
    pub document_exists: bool,
    pub selection_reconciled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelRoute { pub publication: [u64; 2], pub entry: PanelEntry }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelPlan { pub route: PanelRoute, facts: PanelFacts }

pub struct PanelIssuer { next: [u64; 2] }

impl PanelIssuer {
    pub fn new(incarnation: u64) -> Option<Self> {
        (incarnation != 0).then_some(Self { next: [incarnation, 0] })
    }

    pub fn issue(&mut self, facts: PanelFacts, credit: &mut u8) -> Option<PanelPlan> {
        if *credit == 0 || !facts.visible || !facts.document_exists || !facts.selection_reconciled || facts.owner != facts.selected_leaf || facts.content.iter().any(|bits| !f32::from_bits(*bits).is_finite()) || f32::from_bits(facts.content[2]) <= 0.0 || f32::from_bits(facts.content[3]) <= 0.0 { return None; }
        let next = [self.next[0], self.next[1].checked_add(1)?];
        *credit -= 1;
        self.next = next;
        Some(PanelPlan { route: PanelRoute { publication: next, entry: facts.entry }, facts })
    }
}

impl PanelPlan {
    pub fn current(&self, facts: PanelFacts) -> bool { self.facts == facts }
    pub fn content(&self) -> [u32; 4] { self.facts.content }
}
