//! 🥣️ Companion test crate of `semio-s-artifact-raster-raster-mutations-pixels`: the pixel leaf laws that run through the owned-document host. The test files stay at their taxonomy nodes and are mounted here.

#![cfg(test)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path="🎟️fixtures/🦀️.rs"]
mod original_fixtures;
pub(crate) use original_fixtures::{selection_fixture,mutation_fixture,retire_fixture,for_pixel_cases,assert_selection_refused};

#[path = "../../🧮️kernel-job/🧪️tests/🦀️.rs"]
mod kernel_job_tests;
#[path = "../../../🌈️apply-filter/🧪️tests/🦀️.rs"]
mod apply_filter_tests;
#[path = "../../../🧽️erase-similar/🧪️tests/🦀️.rs"]
mod erase_similar_tests;
#[path = "../../../🔄️transform-image/🧪️tests/🦀️.rs"]
mod transform_image_tests;
#[path = "../../../🖌️paint-stroke/🧪️tests/🦀️.rs"]
mod paint_stroke_tests;
#[path = "../../../🪣️fill-region/🧪️tests/🦀️.rs"]
mod fill_region_tests;
#[path = "../../../🫗️fill-selection/🧪️tests/🦀️.rs"]
mod fill_selection_tests;
#[path = "🧮️cases/🦀️.rs"]
mod pixel_cases;
pub(crate) use pixel_cases::run_pixel_cases;
#[path = "../../../🌈️gradient-fill/🧪️tests/🦀️.rs"]
mod gradient_fill_tests;
#[path = "../../../🖌️retouch-stroke/🧪️tests/🦀️.rs"]
mod retouch_stroke_tests;
#[path = "../../../🌈️apply-filter/🧪️tests/🎛️effects/🦀️.rs"]
mod effect_filter_tests;
#[path = "../../../🖌️paint-stroke/🧪️tests/✏️pencil/🦀️.rs"]
mod pencil_tests;
