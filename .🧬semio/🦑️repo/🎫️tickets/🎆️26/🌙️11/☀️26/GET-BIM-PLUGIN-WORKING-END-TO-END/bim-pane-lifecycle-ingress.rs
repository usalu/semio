use std::num::NonZeroU64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PaneLifecycleKind { CommittedMount, Retired }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PaneLifecycle<'a> {
    pub kind: PaneLifecycleKind,
    pub window_id: &'a str,
    pub window_kind: &'a str,
    pub epoch: NonZeroU64,
}

impl<'a> PaneLifecycle<'a> {
    /// 🪪️ Validates the exact selected window and kind before accepting a lifecycle fact.
    pub(super) fn parse(kind: &str, window_id: &'a str, window_kind: &'a str, epoch: &str, selected: Option<&str>, roster: impl Iterator<Item = (&'a str, &'a str)>) -> Option<Self> {
        let kind = match kind { "committedMount" => PaneLifecycleKind::CommittedMount, "retired" => PaneLifecycleKind::Retired, _ => return None };
        if window_id.is_empty() || window_kind.is_empty() || selected != Some(window_id) || epoch.is_empty() || epoch.starts_with('0') || !epoch.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        let epoch = NonZeroU64::new(epoch.parse().ok()?)?;
        let mut matches = roster.filter(|(id, _)| *id == window_id);
        if matches.next() != Some((window_id, window_kind)) || matches.next().is_some() { return None; }
        Some(Self { kind, window_id, window_kind, epoch })
    }
}

/// 🔒️ Ordinary app actions carry no authenticated Worker lifecycle authority.
pub(super) const fn authenticated_worker_ingress() -> bool { false }
