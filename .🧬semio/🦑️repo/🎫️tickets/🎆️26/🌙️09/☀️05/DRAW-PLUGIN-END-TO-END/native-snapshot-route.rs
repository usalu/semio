//! 📬️ Correlates a native actor's snapshot storage to its exact original kernel request.
use super::native_snapshot_folder::{FolderRead, FolderReply, NativeSnapshotFolder};
use super::native_snapshot_scope::{PageRead, Root, digest};
use semio_framework::kernel::{Effect, Event, RequestId, RequestOutcome};
use semio_os_store_sync_native::{BlobClosureProgress, FolderEventLogStorage};
use std::io;

pub const EXTENSION: &str = "semio.framework";
pub const CAPABILITY: &str = "snapshot-raster.blob-plan";

#[derive(Default)]
pub struct NativeSnapshotRoute {
    folder: NativeSnapshotFolder,
}

pub enum Admission {
    Pass(Effect),
    Reply(Event),
    Page(PageRequest),
}

pub struct PageRequest { request: RequestId, worker: FolderRead }
pub struct PageReply { request: RequestId, reply: FolderReply }

impl PageRequest {
    pub fn key(&self) -> PageRead { self.worker.key() }

    pub fn read(self, store: &FolderEventLogStorage, current: &impl Fn() -> bool,
        progress: &mut impl FnMut(BlobClosureProgress)) -> PageReply {
        PageReply { request: self.request, reply: self.worker.read(store, current, progress) }
    }

    pub fn refused(self, error: io::Error) -> PageReply {
        PageReply { request: self.request, reply: self.worker.refused(error) }
    }
}

fn completed(req: RequestId, result: io::Result<Vec<u8>>, fault: impl FnOnce(io::Error) -> Vec<u8>) -> Event {
    let result = match result {
        Ok(bytes) => RequestOutcome::Ok(bytes),
        Err(error) => RequestOutcome::Err(fault(error)),
    };
    Event::Completed { req, result }
}

fn rejected(refusal: super::native_snapshot_scope::Refusal) -> io::Error {
    io::Error::other(format!("snapshot raster request refused: {refusal:?}"))
}

impl NativeSnapshotRoute {
    pub fn active(&self) -> bool { self.folder.active() }

    pub fn while_loading_archive(effect: Effect, fault: impl FnOnce(io::Error) -> Vec<u8>) -> Admission {
        match effect {
            Effect::InvokeExtension { req, extension_id, capability, .. } if extension_id == EXTENSION && capability == CAPABILITY =>
                Admission::Reply(completed(req, Err(io::Error::from(io::ErrorKind::WouldBlock)), fault)),
            other => Admission::Pass(other),
        }
    }

    pub fn remember(&mut self, roots: &[Root]) -> io::Result<()> {
        self.folder.remember(roots).map_err(rejected)
    }

    pub fn admit(&mut self, effect: Effect, fault: impl FnOnce(io::Error) -> Vec<u8>) -> Admission {
        match effect {
            Effect::InvokeExtension { req, extension_id, capability, request_json, .. } if extension_id == EXTENSION && capability == CAPABILITY => {
                Admission::Reply(completed(req, self.folder.accept(&request_json).map(|_| Vec::new()).map_err(rejected), fault))
            }
            Effect::BlobLoad { req, hash } if self.folder.active() => match digest(&hash).and_then(|digest| self.folder.begin(digest)) {
                Ok(worker) => Admission::Page(PageRequest { request: req, worker }),
                Err(refusal) => Admission::Reply(completed(req, Err(rejected(refusal)), fault)),
            },
            other => Admission::Pass(other),
        }
    }

    pub fn pending(&self, request: PageRead) -> bool { self.folder.pending(request) }

    pub fn abandon(&mut self, request: PageRead) { self.folder.abandon(request); }

    pub fn finish(&mut self, receipt: PageReply, fault: impl FnOnce(io::Error) -> Vec<u8>) -> Event {
        completed(receipt.request, self.folder.finish(receipt.reply), fault)
    }
}
