#[path = "replay.rs"]
mod capture;

mod surface {
    include!(env!("CAD_HUB_SURFACE_TESTS"));
}
