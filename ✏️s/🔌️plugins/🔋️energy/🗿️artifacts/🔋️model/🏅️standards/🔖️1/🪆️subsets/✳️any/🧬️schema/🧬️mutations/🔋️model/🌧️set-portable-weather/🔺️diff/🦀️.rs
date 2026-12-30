//! 🔺️ Cold weather change with both independent authorities.
use super::*;

impl SetPortableWeather {
    /// 🧊️ Computes the explicit cold reference delta without mutating its base.
    pub fn reference_diff(&self, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<ReferenceEnergyModelDiff> {
        if !self.valid() || !Self::valid_base(base) {
            return protocol::MutationOutcome::fatal("mutation.invariant", "The weather link and any retained capture must have complete identities.", ["weatherLink"]);
        }
        if self.weather_link == base.weather_link && self.portable_weather == base.portable_weather {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The weather selection and capture are already unchanged.");
        }
        protocol::MutationOutcome::new(ReferenceEnergyModelDiff::portable_weather(self.weather_link.clone(), self.portable_weather.clone()))
    }
}
