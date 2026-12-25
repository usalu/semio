//! 🧪️ Companion white-box laws of `semio-s-artifact-gis-gismap-gis2d`.

#![cfg(test)]
#![allow(unused_imports, unused_qualifications)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;


#[path = "../🔬️unit/🦀️.rs"]
mod unit_tests;
#[path = "../../🎮️commands/🧪️tests/🔬️unit/🦀️.rs"]
mod commands_tests;
#[path = "../../🎭️modes/✏️edit/🪟️windows/🗺️map/🧪️tests/🔬️unit/🦀️.rs"]
mod map_window_tests;
#[path = "../📈️import-scale/🦀️.rs"]
mod import_scale_tests;
#[path = "../📂️import-reload/🦀️.rs"]
mod import_reload_tests;
#[path = "../🪧️pane-smoke/🦀️.rs"]
mod pane_smoke_tests;
