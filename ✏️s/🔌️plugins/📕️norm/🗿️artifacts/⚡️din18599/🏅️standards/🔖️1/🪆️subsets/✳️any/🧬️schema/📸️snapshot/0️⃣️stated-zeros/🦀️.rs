//! 0️⃣ The entries of a building where 0 can be a true value, and the statements a document makes about them.

use super::{BuildingCategory, Din18599Snapshot};
use semio_framework_value::{DslValue, ToValue};
use semio_s_plugin_norm_compliance::{StatedZero, ZeroPath};

const fn rows(non_residential: bool) -> [ZeroPath; 5] {
    [
        ZeroPath {
            template: "dhw.storageLossKwhA",
            member: None,
            used: true,
            hint: ("the plan, photo or data sheet that shows no storage tank", "der Plan, das Foto oder das Datenblatt, das keinen Speicher zeigt"),
        },
        ZeroPath {
            template: "dhw.distributionLossKwhA",
            member: None,
            used: true,
            hint: ("the plan, photo or data sheet that shows the heater at the tap", "der Plan, das Foto oder das Datenblatt, das die Erwärmung an der Zapfstelle zeigt"),
        },
        ZeroPath {
            template: "dhw.specificDemandKwhPersonA",
            member: None,
            used: non_residential,
            hint: ("the plan or the owner's statement that the building has no hot water", "der Plan oder die Angabe des Eigentümers, nach der das Gebäude kein Warmwasser hat"),
        },
        ZeroPath {
            template: "zones[].occupants",
            member: None,
            used: non_residential,
            hint: ("the plan or the use that shows a zone without people", "der Plan oder die Nutzung, die eine Zone ohne Personen zeigt"),
        },
        ZeroPath {
            template: "zones[].lightingPowerWM2",
            member: None,
            used: non_residential,
            hint: ("the plan or photo that shows a zone without lighting", "der Plan oder das Foto, das eine Zone ohne Beleuchtung zeigt"),
        },
    ]
}

const RESIDENTIAL: [ZeroPath; 5] = rows(false);
const NON_RESIDENTIAL: [ZeroPath; 5] = rows(true);

/// 🧭️ Where 0 can be true in a building of `category`; the balance of a dwelling reads neither the hot-water demand per person nor the occupants nor the lighting.
pub fn zero_paths(category: BuildingCategory) -> &'static [ZeroPath] {
    match category {
        BuildingCategory::Residential => &RESIDENTIAL,
        BuildingCategory::NonResidential => &NON_RESIDENTIAL,
    }
}

impl Din18599Snapshot {
    /// 0️⃣ The stated zeros of the document, sorted by path.
    pub fn stated(&self) -> &[StatedZero] {
        self.stated_zeros.as_deref().unwrap_or_default()
    }

    /// 🧭️ [`zero_paths`] of this building.
    pub fn zero_paths(&self) -> &'static [ZeroPath] {
        zero_paths(self.building_category)
    }

    /// 🌳️ The entries [`zero_paths`] names, at their document paths.
    pub fn zero_entries(&self) -> DslValue {
        let object = |fields: Vec<(&str, DslValue)>| DslValue::Object(fields.into_iter().map(|(name, value)| (name.to_owned(), value)).collect());
        let zones = self.zones.iter().map(|zone| object(vec![("id", zone.id.to_value()), ("occupants", zone.occupants.to_value()), ("lightingPowerWM2", zone.lighting_power_w_m2.to_value())])).collect();
        object(vec![("dhw", self.dhw.to_value()), ("zones", DslValue::Array(zones))])
    }
}
