//! 🪪️ Detached selected effect owner capture, to be composed with the paid native transfer.
use semio_renderer_wgpu_shell_prefs::ActiveSession;

/// 🪪️ Resolves only an explicitly attributed, unique mounted controller owner.
pub fn selected_owner<'a>(controller: &str, owner: Option<(&str, u32)>, sessions: impl IntoIterator<Item = &'a ActiveSession>) -> Option<&'a ActiveSession> {
    let (plugin, instance) = owner?;
    if controller.is_empty() || plugin.is_empty() { return None; }
    let mut matching = sessions.into_iter().filter(|session| session.plugin_id == plugin && session.instance_id == instance && session.app.controller_id == controller);
    let session = matching.next()?;
    if matching.next().is_some() { return None; }
    Some(session)
}
