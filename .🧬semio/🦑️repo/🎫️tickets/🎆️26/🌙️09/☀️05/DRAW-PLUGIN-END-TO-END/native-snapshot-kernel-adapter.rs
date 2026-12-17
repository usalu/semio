//! 🔁️ Returns native snapshot effects to the exact kernel exchange that emitted them.
use super::{native_snapshot_actor::{ActorAdmission}, native_snapshot_scope::Root, *};
use semio_os_store_sync_native::FolderEventLogStorage;
use std::collections::VecDeque;
use std::io;

impl KernelClient {
    pub fn remember_native_snapshot_root(
        &self, instance: u32, store: Arc<FolderEventLogStorage>, digest: [u8; 32], size: u64, pages: u32,
    ) -> Result<(), ProgramFault> {
        self.remember_native_snapshot_roots(instance, store, &[Root { digest, size, pages }])
    }

    pub fn remember_native_snapshot_roots(
        &self, instance: u32, store: Arc<FolderEventLogStorage>, roots: &[Root],
    ) -> Result<(), ProgramFault> {
        let actor = {
            let mut registry = self.native_snapshot_actors.lock().map_err(|_| snapshot_registry_fault())?;
            if !registry.contains_instance(instance) { return Err("native snapshot actor has retired".into()); }
            match registry.actor(instance) {
                Some(actor) if actor.store_is(&store) => actor,
                Some(_) => return Err("native snapshot storage does not match the held actor".into()),
                None => registry.bind(instance, store).map_err(|error| error.to_string())?,
            }
        };
        actor.remember(roots).map_err(|error| error.to_string().into())
    }

    pub(super) async fn settle_native_snapshot_effects(
        &self, instance: u32, mut outcome: ExchangeOutcome,
    ) -> Result<ExchangeOutcome, ProgramFault> {
        let actor = self.native_snapshot_actors.lock().map_err(|_| snapshot_registry_fault())?.actor(instance);
        let Some(actor) = actor else { return Ok(outcome) };
        let fault = |error| snapshot_fault(instance, error);
        let mut effects = VecDeque::from(std::mem::take(&mut outcome.effects));
        while let Some(effect) = effects.pop_front() {
            let reply = match actor.admit(effect, fault).map_err(|error| error.to_string())? {
                ActorAdmission::Pass(effect) => { outcome.effects.push(effect); continue; }
                ActorAdmission::Reply(event) => event,
                ActorAdmission::Page(page) => {
                    let request = page.key();
                    let progress_actor = Arc::downgrade(&actor);
                    let reply = page.read_on(&crate::renderer_worker_pool(), move |progress| {
                        if let Some(actor) = progress_actor.upgrade() {
                            actor.record_progress(request, progress);
                        }
                    }).await.map_err(|error| error.to_string())?;
                    let Some(reply) = reply else { return Err("native snapshot actor has retired".into()) };
                    actor.finish(reply, fault).map_err(|error| error.to_string())?
                }
            };
            let mut later = self.exchange_events_on_actor(instance, vec![reply]).await?;
            effects.extend(std::mem::take(&mut later.effects));
            outcome.absorb(later)?;
        }
        Ok(outcome)
    }
}

fn snapshot_registry_fault() -> ProgramFault { "native snapshot actor registry is unavailable".into() }

fn snapshot_fault(instance: u32, error: io::Error) -> Vec<u8> {
    let fault = semio_framework::kernel::extension_routing::extension_fault(
        "snapshot-raster.host-refused", error.to_string(), "semio.framework", Some(instance));
    protocol::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&fault))
}
