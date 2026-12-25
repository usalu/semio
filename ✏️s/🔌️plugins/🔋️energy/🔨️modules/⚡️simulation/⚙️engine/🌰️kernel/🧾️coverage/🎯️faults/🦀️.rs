//! 🎯️ Coverage of faults: thermostat, boiler, chiller and damper faults act on their target; coil fouling does not.

use super::*;

pub const ROW: CollectionCoverage = row("faults", Approximated, &["target_equipment_id", "severity", "availability_schedule_id", "parameters"], &[], &[]);

pub const COIL_CODE: &str = "fault-coil-fouling";

pub const COIL_TEXT: (&str, &str, &str) = (
    COIL_CODE,
    "Coil fouling is ignored: coils are stated by capacity and have no heat transfer coefficient a fouling could reduce.",
    "Registerverschmutzung wird ignoriert: Register sind über ihre Leistung beschrieben und haben keinen Wärmedurchgangswert, den eine Verschmutzung mindern könnte.",
);

pub const TARGET_CODE: &str = "fault-without-target";

pub const TARGET_TEXT: (&str, &str, &str) = (TARGET_CODE, "The fault targets nothing its type can act on and is ignored.", "Der Fehler zielt auf nichts, worauf seine Art wirken kann, und wird ignoriert.");
