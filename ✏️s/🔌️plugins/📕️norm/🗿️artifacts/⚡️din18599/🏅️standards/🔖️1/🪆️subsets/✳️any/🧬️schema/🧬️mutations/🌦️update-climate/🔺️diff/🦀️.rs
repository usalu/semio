//! 🔺️ `update-climate` sparse diff construction — sets the parent-owned climate and re-mints the derived
//! `climateTable` handle from it (design §20.15 model (a); no child content is read).

use crate::update_climate::UpdateClimate;
use semio_s_artifact_norm_din18599_model::{Din18599Snapshot, WireLimits};
use semio_s_artifact_norm_din18599_diff::{Din18599Diff, Din18599ClimatePatch};

//#region 🔖️Diff

pub fn diff(payload: &UpdateClimate, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {
    if let Err(refusal) = payload.new_climate.admit_limits() {
        return protocol::MutationOutcome::fatal("mutation.invariant", refusal.message, Vec::<String>::new());
    }
    if base.climate == payload.new_climate {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Climate profile is already this value.");
    }
    let (old, new) = (&base.climate, &payload.new_climate);
    protocol::MutationOutcome::new(Din18599Diff {
        climate: Some(Din18599ClimatePatch {
            theta_e_c: (old.theta_e_c != new.theta_e_c).then(|| new.theta_e_c.clone()),
            g_h_w_m2: (old.g_h_w_m2 != new.g_h_w_m2).then(|| new.g_h_w_m2.clone()),
        }),
        ..Default::default()
    })
}
