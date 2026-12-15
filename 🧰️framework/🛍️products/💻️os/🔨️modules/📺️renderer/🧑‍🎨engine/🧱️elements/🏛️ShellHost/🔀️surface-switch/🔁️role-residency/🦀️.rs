//! 🔁️ Co-resident roles: a declared editor/viewer pair of one dialect switches in place through one bounded guest command.
pub(crate) const ROLE_RESIDENCY_TOPIC_V1: &str = "semio.os.role-residency/v1";

/// 🔁️ The manifest fields role residency reads; `coordinate` is the canonical dialect coordinate.
pub(crate) struct RoleResidencyApp {
    pub id: String,
    pub role: String,
    pub coordinate: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RoleSwitchPath {
    InPlace,
    OverlappedSuccession,
    Succession,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RoleSwitchCost {
    pub guest_turns_min: u32,
    pub guest_turns_max: Option<u32>,
    pub instances: u32,
    pub transfers: u32,
}

/// 🔁️ One bounded guest command, no instance, no archive transfer.
pub(crate) const IN_PLACE_ROLE_SWITCH_COST: RoleSwitchCost = RoleSwitchCost { guest_turns_min: 1, guest_turns_max: Some(1), instances: 0, transfers: 0 };
/// 🔁️ Open (3 turns) + archive transfer (at least 2) + dispose (1), measured 2026-12-11.
pub(crate) const SUCCESSION_ROLE_SWITCH_COST: RoleSwitchCost = RoleSwitchCost { guest_turns_min: 6, guest_turns_max: None, instances: 1, transfers: 1 };

/// 🔁️ Admits one topic payload against the plugin's own apps and returns the declared coordinate; the error names the broken rule.
pub(crate) fn admit_role_residency(owner: &str, apps: &[RoleResidencyApp], payload: &serde_json::Value) -> Result<String, String> {
    let row = payload.as_object().ok_or("role-residency.shape")?;
    let mut keys: Vec<&str> = row.keys().map(String::as_str).collect();
    keys.sort_unstable();
    if keys != ["coordinate", "owner", "roles", "schema"] {
        return Err("role-residency.shape".into());
    }
    if row["schema"] != ROLE_RESIDENCY_TOPIC_V1 {
        return Err("role-residency.schema".into());
    }
    if row["owner"] != owner {
        return Err("role-residency.owner".into());
    }
    if row["roles"] != serde_json::json!(["editor", "viewer"]) {
        return Err("role-residency.roles".into());
    }
    let coordinate = row["coordinate"].as_str().ok_or("role-residency.shape")?;
    for role in ["editor", "viewer"] {
        if !apps.iter().any(|app| app.role == role && app.coordinate == coordinate) {
            return Err("role-residency.app-missing".into());
        }
    }
    Ok(coordinate.into())
}

/// 🔁️ Picks the switch path from the declarations and the guest's capability, never from the app's name.
pub(crate) fn plan_role_switch(apps: &[RoleResidencyApp], declared: &[String], in_place: bool, overlap: bool, current: &str, target: &str) -> Result<(RoleSwitchPath, RoleSwitchCost), &'static str> {
    let (Some(from), Some(to)) = (apps.iter().find(|app| app.id == current), apps.iter().find(|app| app.id == target)) else {
        return Err("role-switch.app-unknown");
    };
    if from.id == to.id {
        return Err("role-switch.noop");
    }
    if from.coordinate != to.coordinate || from.role == to.role {
        return Err("role-switch.not-siblings");
    }
    if in_place && declared.contains(&from.coordinate) {
        return Ok((RoleSwitchPath::InPlace, IN_PLACE_ROLE_SWITCH_COST));
    }
    Ok((if overlap { RoleSwitchPath::OverlappedSuccession } else { RoleSwitchPath::Succession }, SUCCESSION_ROLE_SWITCH_COST))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
