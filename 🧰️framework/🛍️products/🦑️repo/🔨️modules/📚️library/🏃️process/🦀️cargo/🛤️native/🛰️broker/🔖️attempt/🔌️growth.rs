//! 🔌 Bridges an independently checked supplemental port to one owned compiler unit.

use super::{
    AdmittedPeer, ParentBook, current_book,
    transfer::{Carried, GrowthUnit},
    wire::{Frame, GROWTH_UNAVAILABLE, REFUSAL},
};
use crate::growth::pending::{Claim, Owner, Status};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc::{Receiver, TryRecvError},
};
use std::time::Duration;

pub type Cancelled = Arc<dyn Fn() -> bool + Send + Sync>;

/// 🧾 A genuine supplemental booking with an exact grant size and live revocation channel.
pub struct Funding {
    pub megabytes: u64,
    pub revoked: Receiver<String>,
    release: ReleaseOnDrop,
}

pub(super) struct ReleaseOnDrop(Option<Box<dyn FnOnce() + Send>>);

impl Drop for ReleaseOnDrop {
    fn drop(&mut self) {
        if let Some(release) = self.0.take() {
            release();
        }
    }
}

impl Funding {
    pub fn new(megabytes: u64, revoked: Receiver<String>, release: impl FnOnce() + Send + 'static) -> Self {
        Self { megabytes, revoked, release: ReleaseOnDrop(Some(Box::new(release))) }
    }

    fn live(&self) -> bool {
        matches!(self.revoked.try_recv(), Err(TryRecvError::Empty))
    }
}

/// 🔐 A capacity owner that checks the supplied parent against its own held ledger before accepting the exact request.
pub trait ParentPort: Send + Sync {
    fn acquire(&self, parent: &ParentBook, unit: &str, extra_megabytes: u64, wait: Duration, cancelled: Cancelled) -> Option<Funding>;
}

type Deferred = Carried<Funding, ()>;

pub(crate) struct Pending {
    stop: Arc<AtomicBool>,
    owner: Owner<GrowthUnit, Funding, ()>,
    carried: Mutex<Option<Deferred>>,
}

pub(crate) enum Read {
    Idle,
    Frame(Option<Frame>),
    Closed,
}

pub(crate) enum Verdict {
    Funded(Receiver<String>),
    End,
}

pub(crate) struct Request<'a> {
    pub parent: &'a ParentBook,
    pub peer: &'a AdmittedPeer,
    pub unit: &'a str,
    pub predicted_bytes: u64,
    pub extra_megabytes: u64,
    pub wait: Duration,
    pub pulse: Duration,
    pub gone: Arc<AtomicBool>,
}

impl Pending {
    pub(crate) fn new(stop: Arc<AtomicBool>) -> Self {
        Self { owner: Owner::new(stop.clone()), stop, carried: Mutex::new(None) }
    }

    fn carried(&self) -> std::sync::MutexGuard<'_, Option<Deferred>> {
        self.carried.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub(crate) fn acquire(&self, request: Request<'_>, port: Arc<dyn ParentPort>, mut send: impl FnMut(&str) -> bool, mut read: impl FnMut(Duration) -> Read) -> Verdict {
        let Request { parent: expected, peer, unit, predicted_bytes, extra_megabytes, wait, pulse, gone } = request;
        let unavailable = |send: &mut dyn FnMut(&str) -> bool| {
            send(GROWTH_UNAVAILABLE);
            Verdict::End
        };
        let refused = |send: &mut dyn FnMut(&str) -> bool| {
            send(REFUSAL);
            Verdict::End
        };
        let Some(key) = peer.growth_unit(unit, predicted_bytes, extra_megabytes) else {
            return refused(&mut send);
        };
        let Some((parent, check)) = peer.parent_fence() else {
            return refused(&mut send);
        };
        if !expected.accepts(&parent) {
            return unavailable(&mut send);
        }
        if !peer.begin_growth() {
            return refused(&mut send);
        }
        let owner_current: Cancelled = Arc::new(move || current_book(&check).is_some());
        let connected = || !self.stop.load(Ordering::Acquire) && !gone.load(Ordering::Acquire);
        let mut carried = self.carried().take().filter(|previous| previous.matches(peer, &key));
        let attached = if carried.is_none() {
            let unit = unit.to_owned();
            let Some(attached) = self.owner.start_guarded(key.clone(), wait, gone.clone(), owner_current.clone(), move |cancelled| {
                if cancelled() {
                    return Err(());
                }
                port.acquire(&parent, &unit, extra_megabytes, wait, cancelled.clone()).filter(|funding| !cancelled() && funding.megabytes == extra_megabytes && funding.live()).ok_or(())
            }) else {
                return unavailable(&mut send);
            };
            Some(attached)
        } else {
            None
        };
        let pending = peer.growth_frame("growth-pending");
        loop {
            if !connected() {
                return Verdict::End;
            }
            if !peer.current() || !owner_current() {
                return refused(&mut send);
            }
            let status = match (&attached, &carried) {
                (Some(attached), None) => attached.wait_ready(Duration::ZERO),
                (None, Some(previous)) => previous.wait_ready(Duration::ZERO),
                _ => return refused(&mut send),
            };
            match status {
                Status::Closed => return unavailable(&mut send),
                Status::Ready => {
                    let claim = match (&attached, &carried) {
                        (Some(attached), None) => attached.claim(),
                        (None, Some(previous)) => peer.claim_growth(previous, &key, &self.owner).unwrap_or(Claim::Closed),
                        _ => Claim::Closed,
                    };
                    if let Claim::Answer(Ok(funding)) = claim {
                        if connected() && funding.live() && peer.hold_funding(funding.release) {
                            return Verdict::Funded(funding.revoked);
                        }
                    }
                    return unavailable(&mut send);
                }
                Status::Pending => {}
            }
            if !send(&pending) {
                return Verdict::End;
            }
            match read(pulse) {
                Read::Closed => return Verdict::End,
                Read::Idle => {}
                Read::Frame(Some(frame)) => {
                    let transfer = match (&attached, carried.take()) {
                        (Some(attached), None) => peer.detach_growth(&frame, &gone, &key, &self.owner, attached),
                        (None, Some(previous)) => peer.recarry_growth(&frame, &gone, &key, previous),
                        _ => None,
                    };
                    let Some(transfer) = transfer else {
                        return refused(&mut send);
                    };
                    let mut slot = self.carried();
                    if slot.is_some() || !connected() {
                        return refused(&mut send);
                    }
                    let sequence = transfer.sequence();
                    *slot = Some(transfer);
                    drop(slot);
                    if !send(&peer.growth_frame("growth-detached")) {
                        let mut slot = self.carried();
                        if slot.as_ref().is_some_and(|carry| carry.sequence() == sequence) {
                            slot.take();
                        }
                    }
                    return Verdict::End;
                }
                Read::Frame(_) => return refused(&mut send),
            }
        }
    }
}
