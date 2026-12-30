//! 🧾️ Detached commit and exact foreign-notice ownership for a prevalidated air graph.

use super::air_native_materialize::{materialize, Candidate};
use crate::export::report::object_of;
use crate::model::Model;
use semio_framework_diagnostic::notice::Notice;

/// 🧩️ Only a successful raw graph reader may construct this staged value.
pub(super) struct StagedAirImport {
    pub(super) candidate: Candidate,
    pub(super) records: Vec<(String, String)>,
    pub(super) adu_reference: String,
}

/// ✅️ The record identities returned only after all native rows have committed.
pub(super) struct CommittedAirImport {
    records: Vec<(String, String)>,
    adu_reference: String,
}

/// 📥️ Reserves all destinations, validates the constructed native design and commits it atomically.
pub(super) fn commit(staged: StagedAirImport, model: &mut Model) -> Result<CommittedAirImport, &'static str> {
    let rows = materialize(&staged.candidate, model)?;
    model.air_loops.try_reserve(1).map_err(|_| "central-air.capacity")?;
    model.setpoint_managers.try_reserve(1).map_err(|_| "central-air.capacity")?;
    model.air_system_designs.try_reserve(1).map_err(|_| "central-air.capacity")?;
    model.air_loops.push(rows.air_loop);
    model.setpoint_managers.push(rows.manager);
    if rows.design.validate(model).is_err() {
        model.setpoint_managers.pop();
        model.air_loops.pop();
        return Err("central-air.invalid");
    }
    model.air_system_designs.push(rows.design);
    Ok(CommittedAirImport { records: staged.records, adu_reference: staged.adu_reference })
}

/// 🧹️ Removes only the notices naming exact committed records or their admitted ADU reference.
pub(super) fn remove_owned_notices(notices: &mut Vec<Notice>, ownership: &CommittedAirImport) {
    notices.retain(|notice| {
        let (kind, name) = object_of(notice);
        let unknown_record = notice.code.as_str() == "epjson.object.unknown-type"
            && ownership.records.iter().any(|(owned_kind, owned_name)| owned_kind.as_str() == kind && owned_name.as_str() == name);
        let skipped_adu = notice.code.as_str() == "epjson.zone-equipment.unsupported-type"
            && kind == "ZoneHVAC:AirDistributionUnit" && name == ownership.adu_reference.as_str();
        !(unknown_record || skipped_adu)
    });
}
