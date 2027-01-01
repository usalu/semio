#[allow(unused_imports)]
use crate::{editor::shooting::config::ShootingConfig, editor::shooting::config::ShootingConfigMutation};
#[allow(unused_imports)]
use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
#[allow(unused_imports)]
use crate::ShootingSnapshot;
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::shooting::commands::scene::*;
use crate::editor::shooting::unit_tests::context::{dispatch, dispatch_refused, shooting_app};
use crate::editor::shooting::ShootingCommand;

#[semio_framework_async_macros::async_test]
async fn scene_setters_mutate_lighting() {
    let mut app = shooting_app().await;
    dispatch(&mut app, ShootingCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: 90.0 })).await;
    dispatch(&mut app, ShootingCommand::SetShadowEnabled(set_shadow_enabled::SetShadowEnabled { value: false })).await;
    dispatch(&mut app, ShootingCommand::SetShadowOpacity(set_shadow_opacity::SetShadowOpacity { value: 0.6 })).await;
    dispatch(&mut app, ShootingCommand::SetShadowSoftness(set_shadow_softness::SetShadowSoftness { value: 0.4 })).await;
    let snapshot = app.snapshot().expect("snapshot");
    assert_eq!(snapshot.scene.sun.azimuth, 90.0);
    assert!(!snapshot.scene.shadow.enabled);
    assert_eq!(snapshot.scene.shadow.opacity, 0.6);
    assert_eq!(snapshot.scene.shadow.softness, 0.4);
}

#[semio_framework_async_macros::async_test]
async fn toggle_sun_round_trips_through_ops_and_defaults_off() {
    let mut app = shooting_app().await;
    assert!(!app.snapshot().expect("snapshot").scene.sun.enabled);
    dispatch(&mut app, ShootingCommand::ToggleSun(toggle_sun::ToggleSun { value: true })).await;
    assert!(app.snapshot().expect("snapshot").scene.sun.enabled);
}

#[semio_framework_async_macros::async_test]
async fn shadow_controls_validate_normalized_input() {
    let mut app = shooting_app().await;
    for command in [
        ShootingCommand::SetShadowOpacity(set_shadow_opacity::SetShadowOpacity { value: -0.1 }),
        ShootingCommand::SetShadowSoftness(set_shadow_softness::SetShadowSoftness { value: 1.1 }),
    ] {
        assert!(dispatch_refused(&mut app, command).await.contains("shooting.shadow.value-invalid"));
    }
    dispatch(&mut app, ShootingCommand::SetShadowOpacity(set_shadow_opacity::SetShadowOpacity { value: 0.0 })).await;
    dispatch(&mut app, ShootingCommand::SetShadowSoftness(set_shadow_softness::SetShadowSoftness { value: 1.0 })).await;
    let shadow = &app.snapshot().expect("snapshot").scene.shadow;
    assert_eq!((shadow.opacity, shadow.softness), (0.0, 1.0));
}
