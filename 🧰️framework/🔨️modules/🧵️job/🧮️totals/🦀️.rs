use semio_framework_value::RetainedCloneProgress;

/// 🧮️ What an owner that outlives its turns has spent since it began: 64 bits on every target, so a 32-bit address space never ends a long session. Turn limits stay with `RetainedCloneProgress` and its grant.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RetainedCloneTotal{pub copied_items:u64,pub copied_bytes:u64,pub retained_capacity_bytes:u64,pub released_bytes:u64}

impl RetainedCloneTotal{
    /// ➕️ Adds one turn's receipt.
    #[must_use]
    pub fn add(self,turn:RetainedCloneProgress)->Self{
        let add=|total:u64,part:usize|total.saturating_add(part as u64);
        Self{copied_items:add(self.copied_items,turn.copied_items),copied_bytes:add(self.copied_bytes,turn.copied_bytes),retained_capacity_bytes:add(self.retained_capacity_bytes,turn.retained_capacity_bytes),released_bytes:add(self.released_bytes,turn.released_bytes)}
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
