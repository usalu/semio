//! 🧬️ The owned interpreter's [`ComponentDocumentCodec`]: one compiled component answering the
//! `world actor` `codec` interface (ticket 26/09/18 slice TC3b) for the document schema it owns, so a
//! native host that links no Rust codec for that kind — a wgpu shell that mounted the component —
//! identifies and validates the kind's documents the way the hub's trusted catalog does.

use semio_plugin_host_guest_runtime::{CompiledHandle, GuestRuntimes, owned_compiled};
use semio_plugin_interpreter_runtime::OwnedCompiledGuest;
use semio_os_kernel::os_store::{text_format::ArtifactTextFiles, codec_registry::ComponentDocumentCodec, codec_registry::ComponentDocumentCodecFuture, VcsError};
use std::sync::{Arc, OnceLock};

/// ⛽️ One guest codec call's bound: the fuel cap is the runaway bound and the wall bounds the gap
/// between fuel observations, never the call's total (`OwnedDeadline::NoFuelProgress`) — the same
/// shape and values the hub's trusted catalog arms for the same four exports. A codec export runs no retained actor turn, so it
/// carries no retained authority.
pub const GUEST_CODEC_BUDGET: semio_framework::kernel::Budget = semio_framework::kernel::Budget { retained: semio_framework_actor::RetainedTurnInput { operation: 0, generation: 0, epoch: 0, work: semio_framework_actor::OriginalActorTurnWork { clock_binding: 0, absolute_deadline_us: 0, fuel: 0 }, grant: semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 0 } }, retained_policy: semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 0 }, work_fuel: 0, fuel: 4_000_000_000, deadline_us: 30_000_000, max_effects: 0, max_patch_bytes: 0, max_frames: 0 };

/// 🎫️ [`GUEST_CODEC_BUDGET`]'s shape issued now: the interpreter's deadline is an absolute reading of the process clock, so a call's wall is that reading plus `wall_us`, never the bare duration, which a process older than it has already passed.
pub fn issued_codec_budget(fuel: u64, wall_us: u64) -> semio_framework::kernel::Budget {
    semio_framework::kernel::Budget { fuel, deadline_us: semio_framework_job::default_now_us().unwrap_or(0).saturating_add(wall_us), ..GUEST_CODEC_BUDGET }
}

/// 🧬️ A compiled component and the schema it owns. The fingerprint is asked of the component once
/// and kept: it is a pure function of the component and the schema.
pub struct OwnedComponentDocumentCodec {
    runtime: Arc<GuestRuntimes>,
    compiled: OwnedCompiledGuest,
    schema: String,
    pack_schema_hash: OnceLock<[u8; 32]>,
}

impl OwnedComponentDocumentCodec {
    /// 🧬️ Binds `compiled` to the `schema` it owns; refused unless `runtime` is the owned
    /// interpreter, the only runtime whose codec calls run outside a live actor.
    pub fn try_new(runtime: Arc<GuestRuntimes>, compiled: CompiledHandle, schema: String) -> Result<Self, semio_plugin_guest_contract::PluginHostError> {
        if !matches!(runtime.as_ref(), GuestRuntimes::Owned(_)) {
            return Err(semio_plugin_guest_contract::PluginHostError::Plugin(format!("component codec for {schema:?} needs the owned interpreter")));
        }
        if schema.is_empty() {
            return Err(semio_plugin_guest_contract::PluginHostError::Plugin("component codec needs a document schema".into()));
        }
        let compiled = owned_compiled(&compiled)?.clone();
        Ok(Self { runtime, compiled, schema, pack_schema_hash: OnceLock::new() })
    }

    fn owned(&self) -> &semio_plugin_interpreter_runtime::OwnedRuntime {
        match self.runtime.as_ref() {
            GuestRuntimes::Owned(runtime) => runtime,
            _ => unreachable!("try_new admits only the owned interpreter"),
        }
    }
}

impl ComponentDocumentCodec for OwnedComponentDocumentCodec {
    fn schema(&self) -> &str {
        &self.schema
    }

    fn pack_schema_hash(&self) -> ComponentDocumentCodecFuture<'_, [u8; 32]> {
        Box::pin(async move {
            if let Some(hash) = self.pack_schema_hash.get() {
                return Ok(*hash);
            }
            let hash = self.owned().codec_pack_schema_hash(&self.compiled, &self.schema, issued_codec_budget(GUEST_CODEC_BUDGET.fuel, GUEST_CODEC_BUDGET.deadline_us)).await.map_err(|fault| VcsError::ValidationFailed(format!("component codec.pack-schema-hash({}): {fault}", self.schema)))?;
            Ok(*self.pack_schema_hash.get_or_init(|| hash))
        })
    }

    fn print_mirror<'a>(&'a self, pack: &'a [u8], spr: &'a [u8]) -> ComponentDocumentCodecFuture<'a, ArtifactTextFiles> {
        Box::pin(async move {
            let mirror = self.owned().codec_print_mirror(&self.compiled, &self.schema, pack, spr, issued_codec_budget(GUEST_CODEC_BUDGET.fuel, GUEST_CODEC_BUDGET.deadline_us)).await.map_err(|fault| VcsError::Deserialize(format!("component codec.print-mirror({}): {fault}", self.schema)))?;
            Ok(ArtifactTextFiles { dsl: mirror.dsl, ops: mirror.ops })
        })
    }
}
