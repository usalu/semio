//! 🖍 `shell-view-paint` staging of `chrome-overlays-and-tour`: RENDERER-WP5, the part of the former chunk that plan Appendix B and C, the WP4 re-homing by the call graph and the WP5 size spill assign to this crate.

use super::*;

//#region ShellChrome
//#region 🔖️ChromeOverlaysAndTour
//#endregion 🔖️ChromeOverlaysAndTour
//#endregion ShellChrome

//#region ShellChrome
//#region 🔖️ChromeOverlaysAndTour
//#region 🧯️TransientNoticeAndAgentOverlays
/// 📐️ `top-workbench` — React pins the banner `navbar_height + 8px` from the top, horizontally
/// centred (`left-1/2 -translate-x-1/2`).
pub const TRANSIENT_NOTICE_TOP_GAP: f32 = 8.0;

/// 🆔️ The banner's own dismiss control.
pub const TRANSIENT_NOTICE_CLOSE_CONTROL_ID: &str = "shell.notice.close";

/// 🎨️ `(border, fill, text)` per severity — the themed counterpart of
/// `TRANSIENT_NOTICE_TONE_CLASS`: `info` takes the neutral popover chrome, `warning` the amber
/// tint, `error`/`fatal` the destructive one. Every channel comes from a `Theme` token, never a
/// literal, so the banner re-tints with the active theme like the rest of the chrome.
pub fn transient_notice_tone(severity: semio_framework::Severity, theme: &Theme) -> (Rgba, Rgba, Rgba) {
    use semio_framework::Severity;
    match severity {
        Severity::Info => (theme.border_normal, theme.level_bg[Level::Menu.index()], theme.text),
        Severity::Warning => (theme.warning, theme.warning.with_alpha(0.1), theme.warning),
        Severity::Error | Severity::Fatal => (theme.error, theme.error, theme.active_foreground),
    }
}

/// 📐️ The close control inside the banner — right-aligned, the `ml-single underline` button React
/// renders after the message.
pub fn transient_notice_close_rect(banner: Rect, close_label: &str, theme: &Theme) -> Rect {
    let label_w = (close_label.chars().count() as f32 * theme.font_size_small * 0.6).max(theme.font_size_small);
    Rect::new(banner.x + banner.w - theme.padding_standard - label_w, banner.y + theme.padding_standard, label_w, banner.h - theme.padding_standard * 2.0)
}
//#endregion 🧯️TransientNoticeAndAgentOverlays
//#endregion 🔖️ChromeOverlaysAndTour
//#endregion ShellChrome

//#region ShellChrome
//#region 🔖️ChromeOverlaysAndTour
//#region 🧯️TransientNoticeAndAgentOverlays
//#region 🎬️PluginInstallBand
/// 🆔️ The install band's own cancel control — `cancel_plugin_install`, not a dismiss: the phase is
/// what the band shows, so hiding it without stopping the install would lie about what is running.
pub const PLUGIN_INSTALL_CANCEL_CONTROL_ID: &str = "shell.plugin-install.cancel";

/// 📐️ The band sits directly under the transient notice's own slot, so an install that raises a
/// notice shows both rather than one covering the other.
pub const PLUGIN_INSTALL_TOP_GAP: f32 = 8.0;

/// 🗣️ The band's message for one phase, English first and German through the same
/// [`shell_chrome_string`] table the rest of this chrome reads. `Failed` carries its own reason —
/// that string is the install's, already a sentence, so it is appended rather than replaced.
pub fn plugin_install_banner_text(install: &ShellPluginInstall, is_de: bool) -> String {
    let generation = install.plugin_id == semio_renderer_wgpu_shell_plugins::NATIVE_GENERATION_INSTALL_TARGET;
    let hub = install.plugin_id == semio_renderer_wgpu_shell_plugins::HUB_DISCOVERY_INSTALL_TARGET;
    let key = match (&install.phase, generation, hub) {
        (ShellPluginInstallPhase::Resolving, true, _) => "plugin.generation.resolving",
        (ShellPluginInstallPhase::Loading, true, _) => "plugin.generation.loading",
        (ShellPluginInstallPhase::Cancelled, true, _) => "plugin.generation.cancelled",
        (ShellPluginInstallPhase::Failed(_), true, _) => "plugin.generation.failed",
        (ShellPluginInstallPhase::Resolving, false, true) => "plugin.hub.resolving",
        (ShellPluginInstallPhase::Loading, false, true) => "plugin.hub.loading",
        (ShellPluginInstallPhase::Cancelled, false, true) => "plugin.hub.cancelled",
        (ShellPluginInstallPhase::Failed(_), false, true) => "plugin.hub.failed",
        (ShellPluginInstallPhase::Resolving, false, false) => "plugin.install.resolving",
        (ShellPluginInstallPhase::Loading, false, false) => "plugin.install.loading",
        (ShellPluginInstallPhase::Cancelled, false, false) => "plugin.install.cancelled",
        (ShellPluginInstallPhase::Failed(_), false, false) => "plugin.install.failed",
    };
    let mut head = shell_chrome_string(key, is_de).to_string();
    if !generation && !hub {
        head.push(' ');
        head.push_str(&install.plugin_id);
    }
    if let Some((completed, total)) = install.progress { head.push_str(&format!(" · {completed}/{total}")); }
    if install.is_running() {
        if let Some(detail) = &install.detail {
            if let Some(owner) = &detail.owner {
                head.push_str(" · ");
                head.push_str(owner);
            }
            head.push_str(" · ");
            head.push_str(shell_chrome_string(detail.phase.message_key(), is_de));
            if let Some(percent) = detail.percent {
                head.push_str(&format!(" · {percent}%"));
            }
        }
    }
    match &install.phase {
        ShellPluginInstallPhase::Failed(reason) => format!("{head}: {reason}"),
        _ => head,
    }
}

/// 📐️ The band's own right-aligned action control — cancel while it runs, dismiss once it settled.
pub fn plugin_install_action_rect(band: Rect, action_label: &str, theme: &Theme) -> Rect {
    let label_w = (action_label.chars().count() as f32 * theme.font_size_small * 0.6).max(theme.font_size_small);
    Rect::new(band.x + band.w - theme.padding_standard - label_w, band.y + theme.padding_standard, label_w, band.h - theme.padding_standard * 2.0)
}
//#endregion 🎬️PluginInstallBand
//#endregion 🧯️TransientNoticeAndAgentOverlays
//#endregion 🔖️ChromeOverlaysAndTour
//#endregion ShellChrome

//#region ShellChrome
//#region 🔖️ChromeOverlaysAndTour
//#region 🧯️TransientNoticeAndAgentOverlays
//#region 🚪️DocumentOpenBand
/// 🆔️ The open band's own control: a real cancel while a step is out
/// ([`ShellState::cancel_document_opening`]), a close once the open settled.
pub const DOCUMENT_OPEN_CANCEL_CONTROL_ID: &str = "shell.document-open.cancel";

/// 🔢️ The steps an open takes (a hub document's component, the app instance, then the document), for the
/// band's `step/total`. An open with no hub document to resolve starts at step 2.
pub const DOCUMENT_OPEN_STEPS: u8 = 3;
//#endregion 🚪️DocumentOpenBand
//#endregion 🧯️TransientNoticeAndAgentOverlays
//#endregion 🔖️ChromeOverlaysAndTour
//#endregion ShellChrome
