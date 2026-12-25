//! 🧪️ The main law of imported weather: a run over what the model stores settles with the meters of the built-in run over
//! the same file.

use super::*;
use crate::weather_imported::{imported, run_pack};
use semio_s_plugin_energy_epw::embedded;

#[test]
fn stored_weather_gives_the_results_of_the_built_in_file() {
    let law = weather_law();
    let stored = imported(&embedded::read("denver.epw", DENVER_EPW.as_bytes()).expect("Denver is stored"));
    let pack = run_pack(&stored).expect("stored weather reads");
    let built_in = settle(document_run(law["builtIn"][0]["uri"].as_str(), None).expect("built-in run"));
    let own = settle(document_run(law["linked"]["uri"].as_str(), Some(pack)).expect("stored run"));
    assert_eq!((built_in.0, own.0), (Stepped::Complete, Stepped::Complete));
    for counter in [EnergySimulationRunCounter::HeatingWh, EnergySimulationRunCounter::CoolingWh] {
        assert_eq!(counter_value(&own.1, counter), counter_value(&built_in.1, counter));
    }
    let used = |progress: &ToolRunProgress| run_record(progress).weather.map(|weather| (weather.hours, weather.mean_dry_bulb_c, weather.direct_normal_kwh_m2));
    assert_eq!(used(&own.1), used(&built_in.1));
}
