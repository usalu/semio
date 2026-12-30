//! ↩️ Exact prior weather authority restoration.
use super::*;

impl SetPortableWeather {
    /// ↩️ Captures both complete previous values, including an independently pinned historical capture.
    pub fn reference_inverse(&self, base: &EnergyModelSnapshot) -> Option<Self> {
        if !self.valid() || !Self::valid_base(base) || (self.weather_link == base.weather_link && self.portable_weather == base.portable_weather) { return None; }
        Some(Self { weather_link: base.weather_link.clone(), portable_weather: base.portable_weather.clone() })
    }
}
