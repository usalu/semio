# installs the reactor wiring of the blob port in one go; run from the repo root once semio-framework compiles
import os
M = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
files = {}
def read(p):
    return files[p] if p in files else open(p).read()
def sub(p, old, new):
    s = read(p)
    assert s.count(old) == 1, (p, old, s.count(old))
    files[p] = s.replace(old, new)

T = M + "⚛️reactor/⏲️tasks/"
files[T + "🫙️blobs/🦀️.rs"] = '''//! 🫙️ The blob mailboxes of this actor's instances and the host calls that serve them.

use super::REGISTRY;
use semio_framework::kernel::Effect;
use semio_framework::{MediaClass, MediaForm, MediaType};
use semio_framework_blob_port::{BlobDriver, BlobMailbox, BlobRequest};
use semio_plugin_actor_host::requests;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::task::{Context, Waker};

/// 🚦️ Most blob host calls one instance has under way.
pub const BLOB_CALLS_PER_INSTANCE: usize = 32;

semio_plugin_abi::component_persistent_local! {
    /// 📮️ Each open instance's mailbox and the calls under way for it.
    static BLOB_PORTS: RefCell<BTreeMap<u32, (BlobMailbox, BlobDriver<requests::RequestFuture>)>> = RefCell::new(BTreeMap::new());
}

/// 📮️ The blob mailbox of one instance.
pub fn blob_mailbox(instance: u32) -> BlobMailbox {
    BLOB_PORTS.with(|ports| ports.borrow_mut().entry(instance).or_default().0.clone())
}

/// 🚚️ Takes the answers that are in and sends what may run; the registry's drain then carries the effects out. Every
/// completed host call starts a turn, so no waker is needed.
pub fn drive_blob_ports() {
    let mut context = Context::from_waker(Waker::noop());
    BLOB_PORTS.with(|ports| {
        for (instance, (mailbox, driver)) in ports.borrow_mut().iter_mut() {
            let registry = REGISTRY.with(|registry| registry.for_instance(*instance));
            driver.turn(mailbox, BLOB_CALLS_PER_INSTANCE, &mut context, |request| match request {
                BlobRequest::Write { bytes, .. } => {
                    let bytes = bytes.to_vec();
                    registry.request(move |req| Effect::BlobWrite { req, media_type: MediaType { class: MediaClass::Data, form: MediaForm::Any }, bytes })
                }
                BlobRequest::Load { hash } => {
                    let hash = semio_framework_blob_port::address(hash);
                    registry.request(move |req| Effect::BlobLoad { req, hash })
                }
            });
        }
    });
}

/// 🎨️ The surfaces whose asked blobs arrived or are now known to be missing, each with its instance.
pub fn take_blob_redraws() -> Vec<(u32, String)> {
    BLOB_PORTS.with(|ports| ports.borrow().iter().flat_map(|(instance, (mailbox, _))| mailbox.take_redraw().into_iter().map(|surface| (*instance, surface))).collect())
}

/// 🚪️ Drops a closed instance's mailbox; dropping its calls releases their requests.
pub fn close_blob_port(instance: u32) {
    let port = BLOB_PORTS.with(|ports| ports.borrow_mut().remove(&instance));
    drop(port);
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
'''
files[T + "🫙️blobs/🧪️tests/🦀️.rs"] = '//! 🧪️ Blob mailboxes against the real request registry, answered the way a host completion is.\n\nuse super::*;\nuse semio_framework::kernel::RequestId;\nuse semio_framework_blob_port::{address, BlobFileRead, BlobFileState, BlobFileWrite, BlobReceipt, BlobScope, BlobState, BlobWaiter};\n\nfn answer(request: RequestId, bytes: Vec<u8>) {\n    REGISTRY.with(|registry| {\n        let mut result = Some(Ok(bytes));\n        assert!(registry.resolve_original(request, &mut result));\n        registry.release_completed(request);\n    });\n}\n\nfn host_turn(blobs: &mut BTreeMap<String, Vec<u8>>) -> usize {\n    drive_blob_ports();\n    let effects = REGISTRY.with(|registry| registry.drain());\n    let calls = effects.len();\n    for effect in effects {\n        match effect {\n            Effect::BlobWrite { req, bytes, .. } => {\n                let hash = semio_framework_blob_port::address(semio_framework_hash::hash(&bytes).as_bytes());\n                blobs.insert(hash.clone(), bytes);\n                answer(req, hash.into_bytes());\n            }\n            Effect::BlobLoad { req, hash } => answer(req, blobs.get(&hash).cloned().expect("stored blob")),\n            other => panic!("unexpected effect {other:?}"),\n        }\n    }\n    drive_blob_ports();\n    calls\n}\n\n#[test]\nfn a_file_written_by_one_instance_reaches_a_surface_of_another() {\n    let mut blobs = BTreeMap::new();\n    let bytes: Vec<u8> = (0..200_000u32).map(|at| (at % 253) as u8).collect();\n    let writer = blob_mailbox(11);\n    let mut write = BlobFileWrite::default();\n    write.push(&writer, &bytes).expect("push");\n    let written = write.finish(&writer).expect("finish");\n    while host_turn(&mut blobs) > 0 {}\n    assert_eq!(written.receipt(&writer, None), BlobReceipt::Stored);\n    assert!(take_blob_redraws().is_empty());\n\n    let mut read = BlobFileRead::new(&written.file).expect("read");\n    let render = |read: &mut BlobFileRead| {\n        let _scope = BlobScope::enter(blob_mailbox(12), BlobWaiter::Surface("12:model".into()));\n        let (mailbox, waiter) = BlobScope::current().expect("scope");\n        read.step(&mailbox, Some(&waiter), 64)\n    };\n    assert!(matches!(render(&mut read), BlobFileState::Pending(_)));\n    let mut redraws = 0;\n    let shown = loop {\n        assert!(host_turn(&mut blobs) > 0);\n        let asked = take_blob_redraws();\n        assert_eq!(asked, vec![(12, "12:model".to_string())]);\n        redraws += 1;\n        if let BlobFileState::Ready(shown) = render(&mut read) {\n            break shown;\n        }\n        assert!(redraws < 8);\n    };\n    assert_eq!(shown, bytes);\n    close_blob_port(11);\n    close_blob_port(12);\n}\n\n#[test]\nfn a_closed_instance_releases_its_calls() {\n    let mailbox = blob_mailbox(13);\n    assert_eq!(mailbox.read([5; 32], None), BlobState::Pending);\n    drive_blob_ports();\n    let effects = REGISTRY.with(|registry| registry.drain());\n    let [Effect::BlobLoad { req, hash }] = effects.as_slice() else { panic!("{effects:?}") };\n    assert_eq!(*hash, address(&[5; 32]));\n    close_blob_port(13);\n    REGISTRY.with(|registry| assert!(!registry.resolve_original(*req, &mut Some(Ok(vec![1])))));\n}\n'
sub(T + "📦️packages/🦀️rust/Cargo.toml", "[dev-dependencies]\n", '[dev-dependencies]\nsemio-framework-hash = { workspace = true }\n')
sub(T + "🦀️.rs", '''#[path = "🧷️render-bindings/🦀️.rs"]
pub mod tasks_render_bindings;
''', '''#[path = "🧷️render-bindings/🦀️.rs"]
pub mod tasks_render_bindings;
#[path = "🫙️blobs/🦀️.rs"]
pub mod tasks_blobs;
''')
sub(T + "📦️packages/🦀️rust/Cargo.toml", "[dependencies]\n", '[dependencies]\nsemio-framework-blob-port = { path = "../../../../../../../../🔨️modules/🫙️blob-port/📦️packages/🦀️rust" }\n')
sub(T + "🧵️task-lane/🦀️.rs", '''pub fn cancel_instance_tasks_step(instance: u32, cursor: &mut usize) -> bool {
''', '''pub fn cancel_instance_tasks_step(instance: u32, cursor: &mut usize) -> bool {
    crate::tasks_blobs::close_blob_port(instance);
''')

R = M + "⚛️reactor/🔄️turn/"
sub(R + "🔦️more-work-sources-and-tracing/🦀️.rs", "    for effect in REGISTRY.with(|registry| registry.drain()) {", "    semio_plugin_reactor_tasks::tasks_blobs::drive_blob_ports();\n    for effect in REGISTRY.with(|registry| registry.drain()) {")
sub(R + "🎯️dirty-poll-surfaces/🦀️.rs", '''/// 📡️ Dirties every surface of `instance` after''', '''/// 🫙️ Takes the answered blob calls and dirties every surface that waited on one.
pub(super) fn dirty_blob_surfaces(dirty: &mut DirtyPollOwners) -> Result<(), semio_framework::Fault> {
    semio_plugin_reactor_tasks::tasks_blobs::drive_blob_ports();
    for (instance, surface) in semio_plugin_reactor_tasks::tasks_blobs::take_blob_redraws() {
        let surface = ui_contract::SurfaceId::try_from(surface).map_err(|_| semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new("ui.surface-capacity"), "surface id exceeds fixed text capacity"))?;
        dirty.try_surface(instance, surface).map_err(|_| semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new("ui.dirty-surface-capacity"), "fixed dirty surface authority is saturated"))?;
    }
    Ok(())
}

/// 📡️ Dirties every surface of `instance` after''')
sub(R + "🌀️poll-kernel-turn/🦀️.rs", '''    dispatch_turn_event(runtime, selected_event, &mut dirty, &mut effects, identity, cx).await?;
''', '''    dispatch_turn_event(runtime, selected_event, &mut dirty, &mut effects, identity, cx).await?;
    dirty_blob_surfaces(&mut dirty)?;
''')
sub(R + "🎨️dirty-surface-render/🦀️.rs", "                PATCHES.with(|patches| patches.claim_pending_render(&surface_key));\n                match ", '''                PATCHES.with(|patches| patches.claim_pending_render(&surface_key));
                let _blobs = semio_framework_blob_port::BlobScope::enter(semio_plugin_reactor_tasks::tasks_blobs::blob_mailbox(instance), semio_framework_blob_port::BlobWaiter::Surface(surface_key.clone()));
                match ''')

J = M + "🧵️instance/👷️jobs/📥️staging/⏯️tool-run/🦀️.rs"
sub(J, "            port: entry.port.clone(),\n", "            port: entry.port.clone(),\n            blobs: self.live_runtime_instance_id.map(semio_plugin_reactor_tasks::tasks_blobs::blob_mailbox).unwrap_or_default(),\n")
L = M + "📜️declaration/🧩️app/🛬️lifted/⏯️tool-run/🦀️.rs"
sub(L, "    pub port: ToolRunJobPort,\n", "    pub port: ToolRunJobPort,\n    pub blobs: semio_framework_blob_port::BlobMailbox,\n")
sub(L, "/// - `port` carries the host effects the job asks for and the wake of a job waiting on them.\n", "/// - `port` carries the host effects the job asks for and the wake of a job waiting on them.\n/// - `blobs` is the instance's blob mailbox. A step that reads [`Pending`](semio_framework_blob_port::BlobState) waits on\n///   `port` with `port.request_waker()` as the blob waiter.\n")

def manifest_of(path):
    d = os.path.dirname(path)
    while d:
        for sub_dir in ("📦️packages/🦀️rust/Cargo.toml",):
            if os.path.exists(os.path.join(d, sub_dir)):
                return os.path.join(d, sub_dir)
        d = os.path.dirname(d)
target = os.path.relpath("🧰️framework/🔨️modules/🫙️blob-port/📦️packages/🦀️rust", ".")
for source in (J, L, R + "🎨️dirty-surface-render/🦀️.rs"):
    manifest = manifest_of(source)
    s = read(manifest)
    if "semio-framework-blob-port" not in s:
        relative = os.path.relpath(target, os.path.dirname(manifest))
        sub(manifest, "[dependencies]\n", '[dependencies]\nsemio-framework-blob-port = { path = "%s" }\n' % relative)
    print("manifest", manifest)

for p, s in files.items():
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, "w").write(s)
print(len(files), "files written")
