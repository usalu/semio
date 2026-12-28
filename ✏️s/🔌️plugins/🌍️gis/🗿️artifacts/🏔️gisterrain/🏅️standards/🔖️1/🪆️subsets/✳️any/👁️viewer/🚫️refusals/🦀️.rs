//! 🚫️ Coded, localized refusals of the Terrain viewer's window settings.

use semio_plugin::{Fault, FaultCode, FaultOrigin};
use semio_ui_locale::LocalizedLabel;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Refusal { Window, Camera, Display, Action, Route }

use Refusal::*;

const TABLE: [(Refusal, &str, &str, &str); 5] = [
    (Window, "gis.terrain.viewer.window-required", "Choose the terrain window to configure.", "Wähle das Geländefenster für die Einstellung."),
    (Camera, "gis.terrain.viewer.camera-invalid", "The camera position is invalid.", "Die Kameraposition ist ungültig."),
    (Display, "gis.terrain.viewer.display-invalid", "Choose a listed display and colour ramp, a sun azimuth from 0° to 360° and an altitude from 0° to 90°.", "Wähle eine aufgeführte Darstellung und einen aufgeführten Farbverlauf, einen Sonnenazimut von 0° bis 360° und eine Sonnenhöhe von 0° bis 90°."),
    (Action, "gis.terrain.viewer.action-unknown", "This action is not available in the terrain viewer.", "Diese Aktion ist im Geländebetrachter nicht verfügbar."),
    (Route, "gis.terrain.viewer.retained-route-required", "The window setting could not be applied.", "Die Fenstereinstellung konnte nicht übernommen werden."),
];

impl Refusal {
    pub(crate) fn fault(self) -> Fault {
        let (_, code, en, _) = TABLE[self as usize];
        Fault::new(FaultOrigin::App, FaultCode::new(code), en)
    }
}

/// 🔔️ Registers every viewer refusal in both supported locales.
pub(crate) fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<[(&'static str, LocalizedLabel); 5]> = std::sync::LazyLock::new(|| TABLE.map(|(_, code, en, de)| (code, LocalizedLabel::native(en, de))));
    NOTICES.as_slice()
}
