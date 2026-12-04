//! 🚦️ The dirty gate of every canvas frame loop: a revision counter bumped by each state change, and the rule that a frame is built and submitted only when something changed or work is pending. See [`super`].

/// 🚦️ Revision of the last change versus the revision last presented; idle exactly when they agree and no work is pending.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameGate {
    revision: u64,
    presented: Option<u64>,
}

impl FrameGate {
    /// 🔔️ Records one change of scene, camera, viewport, theme or surface; the next frame builds and submits.
    pub fn invalidate(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn is_idle(&self, pending: bool) -> bool {
        !pending && self.presented == Some(self.revision)
    }

    /// 🎞️ Runs `render` with the current revision only when the frame is not idle; pending work counts as a change. `render` answers whether it presented: a deferred frame (no surface yet, occluded) keeps the gate dirty. Returns whether a frame was presented.
    pub fn frame<E>(&mut self, pending: bool, render: impl FnOnce(u64) -> Result<bool, E>) -> Result<bool, E> {
        if self.is_idle(pending) {
            return Ok(false);
        }
        if pending {
            self.invalidate();
        }
        let revision = self.revision;
        let presented = render(revision)?;
        if presented {
            self.presented = Some(revision);
        }
        Ok(presented)
    }
}

/// 🗃️ The one value built for a revision: a hit returns it untouched, a new revision rebuilds it.
#[derive(Debug)]
pub struct RevisionCache<T> {
    entry: Option<(u64, T)>,
}

impl<T> Default for RevisionCache<T> {
    fn default() -> Self {
        Self { entry: None }
    }
}

impl<T> RevisionCache<T> {
    pub fn get_or_build(&mut self, revision: u64, build: impl FnOnce() -> T) -> &T {
        if self.entry.as_ref().is_none_or(|(held, _)| *held != revision) {
            self.entry = Some((revision, build()));
        }
        &self.entry.as_ref().expect("revision cache holds the entry just built").1
    }

    pub fn clear(&mut self) {
        self.entry = None;
    }
}
