//! 🕸️ Coverage of the airflow network: every stated field is used; zones mix with last substep's temperatures.

use super::*;

pub const ROW: CollectionCoverage = row("airflow_network", Honoured, &["zone_ids", "paths", "wind_speed_ratio"], &[], &[]);

pub const LAGGED_CODE: &str = "airflow-network-lagged";

pub const LAGGED_TEXT: (&str, &str, &str) = (LAGGED_CODE, "Airflows are solved with the zone temperatures of the previous step.", "Die Luftströme werden mit den Zonentemperaturen des vorherigen Schritts berechnet.");

pub const INFILTRATION_CODE: &str = "infiltration-replaced-by-airflow-network";

pub const INFILTRATION_TEXT: (&str, &str, &str) =
    (INFILTRATION_CODE, "Infiltration objects of zones in the airflow network are ignored: the network computes their airflow.", "Infiltrationsobjekte von Zonen im Luftströmungsnetz werden ignoriert: Das Netz berechnet ihren Luftstrom.");
