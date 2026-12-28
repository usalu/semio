//! 🔗 Bounded lookup of an existing workbook relationship owner and its edges.

use semio_s_artifact_stdio_zip_opc::opc::OpcPackage;

/// 📁 Selects a relationship owner by its exact canonical package path.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorkbookRelationshipOwnerCursor {
    low: usize,
    high: usize,
    offset: usize,
    started: bool,
    complete: bool,
    selected: Option<usize>,
}

impl WorkbookRelationshipOwnerCursor {
    /// ⏭️ Performs a bounded, lexical binary search of the sorted owner rows.
    pub fn advance(&mut self, package: &OpcPackage, owner: &[u8], maximum_work: usize) -> (usize, bool) {
        let groups = package.relationships.as_rows();
        let mut used = 0;
        while used < maximum_work && !self.complete {
            used += 1;
            if !self.started {
                self.high = groups.len();
                self.started = true;
                continue;
            }
            if self.low >= self.high {
                self.complete = true;
                continue;
            }
            let middle = self.low + (self.high - self.low) / 2;
            let Some((candidate, _)) = groups.get(middle) else { self.complete = true; break };
            let length = candidate.len().min(owner.len());
            let mut order = std::cmp::Ordering::Equal;
            if self.offset < length {
                order = candidate.as_bytes()[self.offset].cmp(&owner[self.offset]);
                self.offset += 1;
                if order.is_eq() && self.offset < length { continue; }
            }
            if order.is_eq() { order = candidate.len().cmp(&owner.len()); }
            self.offset = 0;
            match order {
                std::cmp::Ordering::Less => self.low = middle + 1,
                std::cmp::Ordering::Greater => self.high = middle,
                std::cmp::Ordering::Equal => {
                    self.selected = Some(middle);
                    self.complete = true;
                }
            }
        }
        (used, self.complete)
    }

    /// 📍 Returns the published owner position once its exact path is found.
    pub fn index(&self) -> Option<usize> { self.selected }
}

/// 🔗️ Incremental owner and relationship-ID selection without copying package strings.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetRelationshipCursor {
    owner: WorkbookRelationshipOwnerCursor,
    relationship: usize,
    offset: usize,
    complete: bool,
    selected: Option<usize>,
}

#[derive(Clone, Copy)]
enum RelationshipMatch<'a> { Id(&'a str), TypeSuffix(&'a str) }

impl WorksheetRelationshipCursor {
    /// ⏭️ Examines at most the granted owner or ID bytes against an unchanged package.
    pub fn advance(&mut self, package: &OpcPackage, owner: &[u8], id: &str, maximum_work: usize) -> (usize, bool) {
        self.advance_for(package, owner, RelationshipMatch::Id(id), maximum_work)
    }

    /// 🔎 Finds a relationship whose type matches the required suffix.
    pub fn advance_type_suffix(&mut self, package: &OpcPackage, owner: &[u8], suffix: &str, maximum_work: usize) -> (usize, bool) {
        self.advance_for(package, owner, RelationshipMatch::TypeSuffix(suffix), maximum_work)
    }

    fn advance_for(&mut self, package: &OpcPackage, owner: &[u8], selection: RelationshipMatch<'_>, maximum_work: usize) -> (usize, bool) {
        if self.complete { return (0, true); }
        let (mut used, ready) = self.owner.advance(package, owner, maximum_work);
        if !ready { return (used, false); }
        let Some((_, relationships)) = self.owner.index().and_then(|index| package.relationships.as_rows().get(index)) else {
            self.complete = true;
            return (used, true);
        };
        while used < maximum_work && !self.complete {
            used += 1;
            let Some(relationship) = relationships.get(self.relationship) else { self.complete = true; break };
            let (candidate, expected) = match selection {
                RelationshipMatch::Id(id) => (relationship.id.as_bytes(), id.as_bytes()),
                RelationshipMatch::TypeSuffix(suffix) => {
                    let bytes = relationship.rel_type.as_bytes();
                    let offset = bytes.len().saturating_sub(suffix.len());
                    (&bytes[offset..], suffix.as_bytes())
                }
            };
            if candidate.len() != expected.len() || (self.offset < expected.len() && candidate[self.offset] != expected[self.offset]) {
                self.relationship += 1;
                self.offset = 0;
                continue;
            }
            if self.offset < expected.len() { self.offset += 1; }
            if self.offset == expected.len() { self.selected = Some(self.relationship); self.complete = true; }
        }
        (used, self.complete)
    }

    /// 🗂️ Returns the located workbook owner even when it lacks the requested relationship ID.
    pub fn owner_index(&self) -> Option<usize> { self.owner.index() }

    /// 🔢 Returns the matched row’s physical index within its owner.
    pub fn relationship_index(&self) -> Option<usize> { self.selected }

    /// 📍️ Borrows the selected relationship target after completion.
    pub fn target<'a>(&self, package: &'a OpcPackage) -> Option<&'a str> {
        let (_, relationships) = package.relationships.as_rows().get(self.owner.index()?)?;
        relationships.get(self.selected?).map(|relationship| relationship.target.as_str())
    }
}

