use semio_s_artifact_bim_model_gestures::editor::bim::commands::world_pointer_up::{handle, WorldPointerUp};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::{ctx, demo, run};

#[semio_framework_async_macros::async_test]
async fn a_release_without_a_usable_point_does_nothing_and_the_pixel_size_reaches_the_gesture() {
    let payload = WorldPointerUp { position: Vec::new(), ..Default::default() };
    let emit = run(&demo(), |doc, cfg| handle(&payload, doc, cfg, &mut ctx(&[]))).expect("nothing to do");
    assert!(emit.artifact_mutations.is_empty() && emit.effects.is_empty());
    let raw = WorldPointerUp { position: vec![1.0, 2.0, 3.0], units_per_pixel: 0.01, alt_key: true, ..Default::default() }.raw();
    assert_eq!((raw.ground, raw.pixel, raw.modifiers.alt), (Some([1.0, 2.0]), Some(0.01), true));
}
