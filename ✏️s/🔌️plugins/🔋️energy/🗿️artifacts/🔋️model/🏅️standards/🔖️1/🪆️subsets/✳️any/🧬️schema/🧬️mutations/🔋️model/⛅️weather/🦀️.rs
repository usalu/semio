//! ⛅️ Energy model mutation domain `model-weather`: `unbind-weather-file`, `bind-weather-file`.

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_s_artifact_energy_model_diff as diff;
extern crate semio_s_artifact_energy_model_diff_patch as diff_patch;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;

use crate::diff::ReferenceEnergyModelDiff as EnergyModelDiff;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️LinkRoles
/// 🌦️ The `weather_link` slot's role name — one constant shared by the bind/unbind pair.
pub const WEATHER_LINK_ROLE: &str = "weather";
//#endregion 🔖️LinkRoles

#[path = "."]
pub mod unbind_weather_file {
    #[path = "../🌤️unbind-weather-file/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🌤️unbind-weather-file/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../🌤️unbind-weather-file/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🌤️unbind-weather-file/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

#[path = "."]
pub mod bind_weather_file {
    #[path = "../🌦️bind-weather-file/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🌦️bind-weather-file/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "../🌦️bind-weather-file/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🌦️bind-weather-file/↩️inverse/🦀️.rs"]
    pub mod inverse;
}

pub use unbind_weather_file::{unbind_weather_file, UnbindWeatherFile};
pub use bind_weather_file::{bind_weather_file, BindWeatherFile};
#[path = "../🌧️set-portable-weather/🦀️.rs"]
pub mod set_portable_weather;
pub use set_portable_weather::SetPortableWeather;

#[cfg(test)]#[path="🧪️tests/🔗️operation/🦀️.rs"]mod link_operation;
#[cfg(test)]use semio_framework_value_testing_allocator as _;
