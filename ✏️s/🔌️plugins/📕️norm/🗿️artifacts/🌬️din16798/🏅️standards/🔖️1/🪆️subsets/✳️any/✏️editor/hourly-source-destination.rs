//! 🎯️ The selected DIN hourly source destination bound to an original document revision.
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
use semio_s_plugin_norm_app_surface::{parse_path, PathSegment};

/// 📨️ Source action intent matching the hourly source destination schema.
pub struct HourlySourceAction {
    pub path: String,
    pub base_revision: [u8; 32],
}

/// 🪢️ A source destination admitted against the captured selection and document revision.
pub struct HourlySourceDestination {
    path: String,
    revision: [u8; 32],
}

fn valid(path: &str, revision: &[u8; 32], current: &[u8; 32], selected_zone: &str, document: &Din16798Snapshot) -> Option<()> {
    if revision != current || path.len() > 1024 { return None; }
    let segments = parse_path(path).ok()?;
    let [PathSegment::Field(collection), PathSegment::Id(zone), PathSegment::Field(field)] = segments.as_slice() else { return None };
    if collection != "zones" || field != "hourlyComfort" || zone != selected_zone || path != format!("zones[id={zone}].hourlyComfort") { return None; }
    if document.zones.iter().filter(|item| item.id.as_str() == zone.as_str()).count() != 1 { return None; }
    let binding = semio_s_artifact_norm_din16798_mutations::EDIT_RULES.setter_binding(path)?;
    if binding.boundary != path || !binding.relative.is_empty() || binding.rule.kind != "change-zone-hourly-comfort" { return None; }
    Some(())
}

impl HourlySourceDestination {
    /// 🌱️ Admits only the exact existing selected-zone hourly setter at the captured revision.
    pub fn admit(action: &HourlySourceAction, current: &[u8; 32], selected_zone: &str, document: &Din16798Snapshot) -> Option<Self> {
        valid(&action.path, &action.base_revision, current, selected_zone, document)?;
        Some(Self { path: action.path.clone(), revision: action.base_revision })
    }

    /// 🔐️ Rechecks the original destination against the current authoritative context.
    pub fn matches(&self, current: &[u8; 32], selected_zone: &str, document: &Din16798Snapshot) -> bool {
        valid(&self.path, &self.revision, current, selected_zone, document).is_some()
    }

    /// 📍️ Returns the canonical edit path captured with this source.
    pub fn path(&self) -> &str { &self.path }
}
