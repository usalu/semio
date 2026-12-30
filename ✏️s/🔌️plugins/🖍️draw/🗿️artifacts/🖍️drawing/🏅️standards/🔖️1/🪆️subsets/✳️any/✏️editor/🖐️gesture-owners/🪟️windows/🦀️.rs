//! 🪟️ Fixed per-window indexes of the drawing instance's live gesture owners.

use super::*;

#[derive(Default)]
pub struct DrawingGestureWindow {
    pub active: Option<(FixedOperationKey, SceneIdentity)>,
    pub waiting: Option<(FixedOperationKey, Option<u64>, u32)>,
}

pub struct DrawingGestureWindows {
    pub slots: [DrawingGestureWindow; DRAWING_GESTURE_OPERATION_SLOTS],
    pub current: Option<usize>,
}

impl Default for DrawingGestureWindows {
    fn default() -> Self { Self { slots: std::array::from_fn(|_| DrawingGestureWindow::default()), current: None } }
}

impl DrawingGestureWindows {
    /// 🎯️ Resolves only an attached canvas instance of this app.
    pub fn canvas_window_id(view: &semio_plugin::ViewModel) -> Option<&str> {
        view.window_id.as_deref().filter(|id| view.window_instances.iter().any(|window| window.id == *id && window.window_kind_id == canvas_window::DRAWING_PLAY_WINDOW_CANVAS))
    }

    /// 🎰️ Names the registry slot independently of host operation ID spacing and generation bits.
    pub fn operation_key(slot: usize, generation: semio_framework_job::Generation) -> FixedOperationKey {
        FixedOperationKey::new(semio_framework_job::OperationId((slot as u64) ^ generation.0.rotate_left(17)), generation)
    }

    pub fn find(&self, window: Option<&str>, operations: &semio_framework_job_registry::FixedOperationRegistry<DrawingGestureOperationOwner, DRAWING_GESTURE_OPERATION_SLOTS>) -> Option<usize> {
        self.slots.iter().position(|slot| {
            slot.active.and_then(|(key, _)| operations.get(key)).and_then(|owner| owner.session.as_ref()).is_some_and(|session| session.window_id.as_deref() == window)
        })
    }

    pub fn reserve(&self, window: Option<&str>, operations: &semio_framework_job_registry::FixedOperationRegistry<DrawingGestureOperationOwner, DRAWING_GESTURE_OPERATION_SLOTS>) -> Option<usize> {
        self.find(window, operations).or_else(|| self.slots.iter().position(|slot| slot.active.is_none() && slot.waiting.is_none()))
    }

    pub fn active(&self, slot: Option<usize>) -> Option<(FixedOperationKey, SceneIdentity)> {
        slot.and_then(|index| self.slots.get(index)).and_then(|slot| slot.active)
    }

    pub fn clear(&mut self) {
        for slot in &mut self.slots { *slot = DrawingGestureWindow::default(); }
        self.current = None;
    }

    pub fn forget(&mut self, key: FixedOperationKey) {
        if let Some(slot) = self.slots.iter_mut().find(|slot| slot.active.is_some_and(|(active, _)| active == key)) {
            slot.active = None;
            if slot.waiting.is_some_and(|(waiting, _, _)| waiting == key) { slot.waiting = None; }
        }
    }
}
