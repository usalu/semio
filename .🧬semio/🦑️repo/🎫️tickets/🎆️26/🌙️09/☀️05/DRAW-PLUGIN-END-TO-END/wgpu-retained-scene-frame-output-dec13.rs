//! 🎁 Owns host paint effects until a retained frame can transfer them.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use std::any::Any;

pub trait SceneFrameEffects: Any + Send {
    /// 📏 Quotes private work needed before the frame can seal the effect payload.
    fn next_prepare_demand(&self) -> RetainedCloneGrant {
        RetainedCloneGrant::default()
    }

    /// 📏 Quotes the next retained retirement unit.
    fn next_close_demand(&self) -> RetainedCloneGrant;

    /// ♻️ Returns completion only after all owned effect payloads have retired.
    fn close_step(&mut self, grant: RetainedCloneGrant) -> (bool, RetainedCloneProgress);
}

/// 🧺 Keeps scene output private through paint, preparation, append, and cancellation.
#[derive(Default)]
pub struct SceneFrameOutput {
    payload: Option<Box<dyn SceneFrameEffects>>,
    sealed: bool,
    retiring: bool,
    payload_empty: bool,
}

fn covers(grant: RetainedCloneGrant, demand: RetainedCloneGrant) -> bool {
    grant.maximum_items >= demand.maximum_items
        && grant.maximum_copy_bytes >= demand.maximum_copy_bytes
        && grant.maximum_capacity_bytes >= demand.maximum_capacity_bytes
        && grant.maximum_release_bytes >= demand.maximum_release_bytes
        && grant.maximum_depth >= demand.maximum_depth
}

impl SceneFrameOutput {
    pub fn is_empty(&self) -> bool {
        self.payload.is_none()
    }

    pub fn is_sealed(&self) -> bool {
        self.sealed
    }

    /// 📥 Transfers a paid paint payload into the frame.
    pub fn install(&mut self, payload: Box<dyn SceneFrameEffects>) -> Result<(), Box<dyn SceneFrameEffects>> {
        if self.sealed || self.retiring || self.payload.is_some() {
            return Err(payload);
        }
        self.payload = Some(payload);
        Ok(())
    }

    pub fn get_mut<T: SceneFrameEffects>(&mut self) -> Option<&mut T> {
        if self.sealed || self.retiring {
            return None;
        }
        (self.payload.as_deref_mut()? as &mut dyn Any).downcast_mut()
    }

    /// 🔒 Makes the payload immutable during the retained append.
    pub fn seal(&mut self) -> bool {
        if self.retiring {
            return false;
        }
        self.sealed = true;
        true
    }

    /// 📤 Transfers prepared effects to the enclosing unpublished frame.
    pub fn take_prepared<T: SceneFrameEffects>(&mut self) -> Option<Box<T>> {
        if !self.sealed || self.retiring || !(self.payload.as_deref()? as &dyn Any).is::<T>() {
            return None;
        }
        let payload: Box<dyn Any + Send> = self.payload.take()?;
        payload.downcast().ok()
    }

    /// 🧾 Quotes host preparation while the candidate is still private.
    pub fn next_prepare_demand(&self) -> RetainedCloneGrant {
        if self.sealed || self.retiring {
            return RetainedCloneGrant::default();
        }
        self.payload.as_deref().map_or_else(RetainedCloneGrant::default, SceneFrameEffects::next_prepare_demand)
    }

    pub fn prepare_admitted(&self, grant: RetainedCloneGrant) -> bool {
        !self.sealed && !self.retiring && covers(grant, self.next_prepare_demand())
    }

    pub fn next_close_demand(&self) -> RetainedCloneGrant {
        let Some(payload) = self.payload.as_deref() else { return RetainedCloneGrant::default() };
        if !self.payload_empty {
            return payload.next_close_demand();
        }
        RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: std::mem::size_of_val(payload),
            maximum_depth: 1, ..RetainedCloneGrant::default() }
    }

    /// 🚪 Disables handoff before advancing one paid retirement unit.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Option<RetainedCloneProgress> {
        self.retiring = true;
        let demand = self.next_close_demand();
        if !covers(grant, demand) {
            return None;
        }
        let Some(payload) = self.payload.as_deref_mut() else { return Some(RetainedCloneProgress::default()) };
        if self.payload_empty {
            self.payload = None;
            return Some(RetainedCloneProgress { released_bytes: demand.maximum_release_bytes,
                ..RetainedCloneProgress::default() });
        }
        let (empty, progress) = payload.close_step(grant);
        self.payload_empty = empty;
        Some(progress)
    }
}
