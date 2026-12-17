from pathlib import Path
from difflib import unified_diff

ticket = Path(__file__).parent
plugin = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
jobs = plugin / "🧵️instance/👷️jobs"
changes = {}

def edit(path, old, new):
    original = path.read_text()
    live = changes.get(path, (original, original))[1]
    if live.count(old) != 1:
        raise ValueError(f"{path}: anchor count {live.count(old)}")
    modified = live.replace(old, new)
    changes[path] = (original, modified)

edit(plugin / "📜️declaration/🧩️app/🦀️.rs", "pub mod tool_contract;\n", """pub mod tool_contract;
pub use tool_contract::{reserved_blob_pages, ArtifactReservedHostObserver, ArtifactReservedHostPort, ReservedHostPort};
""")

edit(plugin / "⚛️reactor/⏲️tasks/🔗️extension-continuation/🦀️.rs",
     "use semio_plugin_actor_host::requests;\n",
     """use semio_plugin_actor_host::requests;
pub use requests::{OwnedRequestRefusal, SharedRequestReceiver};
""")

path = jobs / "📥️staging/🧾️typed-operations/🦀️.rs"
edit(path, "impl<A: ArtifactApp> ToolOperations<A> {\n", """/// 📤️ Sends one queued page through the exact mounted actor under the original worker turn.
fn dispatch_reserved_blob_write<A: ArtifactApp>(
    operation: &MountedTypedCommandFullOperation<A>,
    instance: u32,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<RetainedCloneProgress, semio_framework_job::OriginalTurnFailure> {
    use semio_plugin_reactor_tasks::tasks_extension_continuation::{OwnedRequestRefusal, SharedRequestReceiver, host_for_instance};
    use semio_plugin_decl_app::reserved_blob_pages::exchange::{PageExchange, PageRequest};
    if operation.reserved_host_observer.is_none() {
        return Ok(RetainedCloneProgress::default());
    }
    if operation.meta.instance_id != instance {
        return Err(ValueError::invariant("original blob page belongs to another mounted actor").into());
    }
    let grant = cx.retained_grant();
    let Some((dispatched, work)) = cx.with_original_source_effect(grant, |source, effect| {
        operation.visit_reserved_host_port(source, |port| {
            let Some(exchange) = (port as &dyn std::any::Any).downcast_ref::<PageExchange<SharedRequestReceiver>>() else {
                return Err(ValueError::invariant("original reserved host port is unrecognized").into());
            };
            let mut progress = RetainedCloneProgress::default();
            let submitted = exchange.actor_submit(|PageRequest { scope, bytes }| {
                let host = host_for_instance(instance);
                let media = semio_framework::MediaType {
                    class: semio_framework::MediaClass::Data,
                    form: semio_framework::MediaForm::Value,
                };
                match host.blob_write_retained_funded(media, bytes, std::task::Waker::noop().clone(), effect) {
                    Ok((receiver, paid)) => {
                        progress = paid;
                        Ok(receiver)
                    }
                    Err(OwnedRequestRefusal::Deferred(_, bytes)) => Err((None, PageRequest { scope, bytes })),
                    Err(OwnedRequestRefusal::Fault(fault, _, bytes)) => Err((Some(fault), PageRequest { scope, bytes })),
                }
            });
            match submitted {
                Ok(_) | Err(None) => Ok(progress),
                Err(Some(fault)) => Err(semio_framework_job::OriginalTurnFailure::from(fault)),
            }
        })
    })? else {
        return Ok(RetainedCloneProgress::default());
    };
    cx.consume_work(work);
    let progress = dispatched?.transpose()?.unwrap_or_default();
    if progress != RetainedCloneProgress::default() {
        cx.consume_retained(progress)?;
    }
    Ok(progress)
}

impl<A: ArtifactApp> ToolOperations<A> {
""")

live = path.read_text()
old = "            let stepped=cx.with_retained_loan(grant,|same|operation.drive_worker_step(same));"
new = """            let stepped = if let Some(instance) = self.live_runtime_instance_id.filter(|_| !closing) {
                cx.with_retained_loan(grant, |same| {
                    let dispatched = dispatch_reserved_blob_write(operation, instance, same)?;
                    if dispatched == RetainedCloneProgress::default() {
                        operation.drive_worker_step(same)
                    } else {
                        Ok(PluginLifecycleStep::Progress(dispatched))
                    }
                })
            } else {
                cx.with_retained_loan(grant, |same| operation.drive_worker_step(same))
            };"""
edit(path, old, new)
(ticket / "mounted-raster-actor.DRAFT.patch").write_text("".join(
    line for path, (live, modified) in changes.items() for line in unified_diff(
        live.splitlines(keepends=True), modified.splitlines(keepends=True), f"a/{path}", f"b/{path}")))
