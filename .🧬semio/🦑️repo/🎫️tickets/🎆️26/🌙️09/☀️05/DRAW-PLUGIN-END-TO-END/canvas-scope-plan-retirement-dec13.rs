//! ♻️ Retire one owned Canvas scope-plan allocation per funded step.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use semio_renderer_wgpu_scene_state::{CanvasScopeIdentity, CanvasScopeOp};
use std::mem::{ManuallyDrop, size_of};

/// 📦 Retains the exact plan until every nested allocation is retired.
pub struct CanvasScopePlanRetirement {
    ops: ManuallyDrop<Vec<CanvasScopeOp>>,
}

/// ❌ The next physical release could not be represented.
#[derive(Debug, PartialEq, Eq)]
pub enum CanvasScopeRetirementError { Capacity }

fn scope_owned_string(op: &CanvasScopeOp) -> Option<&String> {
    match op {
        CanvasScopeOp::Begin(scope) => match &scope.identity {
            CanvasScopeIdentity::Group(id) if id.capacity() != 0 => Some(id),
            _ if scope.blend_mode.capacity() != 0 => Some(&scope.blend_mode),
            _ => None,
        },
        CanvasScopeOp::End(CanvasScopeIdentity::Group(id)) if id.capacity() != 0 => Some(id),
        _ => None,
    }
}

fn take_scope_owned_string(op: &mut CanvasScopeOp) -> Option<String> {
    match op {
        CanvasScopeOp::Begin(scope) => match &mut scope.identity {
            CanvasScopeIdentity::Group(id) if id.capacity() != 0 => Some(std::mem::take(id)),
            _ if scope.blend_mode.capacity() != 0 => Some(std::mem::take(&mut scope.blend_mode)),
            _ => None,
        },
        CanvasScopeOp::End(CanvasScopeIdentity::Group(id)) if id.capacity() != 0 => Some(std::mem::take(id)),
        _ => None,
    }
}

impl CanvasScopePlanRetirement {
    /// 📥 Transfers the original plan without cloning or releasing it.
    pub fn new(ops: Vec<CanvasScopeOp>) -> Self { Self { ops: ManuallyDrop::new(ops) } }

    /// 🏁 Reports terminal ownership, including vector backing.
    pub fn is_empty(&self) -> bool { self.ops.is_empty() && self.ops.capacity() == 0 }

    /// 📏 Quotes the next single original allocation or item retirement.
    pub fn next_demand(&self) -> Result<RetainedCloneGrant, CanvasScopeRetirementError> {
        if self.is_empty() { return Ok(RetainedCloneGrant::default()); }
        let release = if let Some(op) = self.ops.last() {
            scope_owned_string(op).map_or(0, String::capacity)
        } else {
            self.ops.capacity().checked_mul(size_of::<CanvasScopeOp>()).ok_or(CanvasScopeRetirementError::Capacity)?
        };
        Ok(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: release, maximum_depth: 1, ..Default::default() })
    }

    /// 🧩 Advances one admitted unit, leaving the owner untouched on refusal.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<(bool, RetainedCloneProgress), CanvasScopeRetirementError> {
        let demand = self.next_demand()?;
        if self.is_empty() { return Ok((true, RetainedCloneProgress::default())); }
        if grant.maximum_items < demand.maximum_items || grant.maximum_release_bytes < demand.maximum_release_bytes || grant.maximum_depth < demand.maximum_depth {
            return Ok((false, RetainedCloneProgress::default()));
        }
        if let Some(op) = self.ops.last_mut() {
            if let Some(value) = take_scope_owned_string(op) { drop(value); } else { self.ops.pop(); }
        } else {
            drop(std::mem::take(&mut *self.ops));
        }
        Ok((self.is_empty(), RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }
}

impl Drop for CanvasScopePlanRetirement {
    fn drop(&mut self) {
        if self.is_empty() { unsafe { ManuallyDrop::drop(&mut self.ops) } }
        else if !std::thread::panicking() { panic!("Canvas scope plan abandoned before retirement"); }
    }
}
