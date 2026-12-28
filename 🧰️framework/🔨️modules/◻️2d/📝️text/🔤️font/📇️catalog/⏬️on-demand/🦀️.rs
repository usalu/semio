//! ⏬️ Fonts too large to ship with the start of the app: fetched when a text needs a character only they cover.
use std::collections::BTreeMap;

#[path = "📊️coverage/🦀️.rs"]
pub mod coverage;

/// 📄️ One font the app fetches from its own files.
pub struct OnDemandFont {
    pub family: &'static str,
    pub file: &'static str,
    pub byte_size: u64,
    /// 🔗️ With `byte_size` the file's address in the blob store.
    pub root: &'static str,
    pub coverage: &'static [(u32, u32)],
}

/// 🪜️ The order in which on-demand fonts stand behind the bundled fallbacks, the same for everyone.
pub const ON_DEMAND_FONTS: &[OnDemandFont] = &[OnDemandFont {
    family: "Noto Sans CJK SC",
    file: "🧰️framework/🛍️products/📓️print/🖼️assets/🔤️font/🌏️noto-sans-cjk-sc/🌏️NotoSansCJKsc-Regular.otf",
    byte_size: 16_437_364,
    root: "a246178531281cee3dc1e06583c5c3390d507448a9827a6887b095b674bf961b",
    coverage: coverage::NOTO_SANS_CJK_SC,
}];

/// 🚦️ Where an on-demand font stands on this host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OnDemandState {
    #[default]
    Absent,
    Loading,
    Ready,
    Offline,
    Changed,
}

impl OnDemandFont {
    /// 🔎️ Whether the font maps `scalar`.
    pub fn covers(&self, scalar: u32) -> bool {
        let at = self.coverage.partition_point(|range| range.1 < scalar);
        self.coverage.get(at).is_some_and(|range| range.0 <= scalar)
    }
}

/// 🧮️ The fonts that carry the characters the bundled fonts lack, in declared order.
pub fn needed_on_demand_fonts(missing: &[char]) -> Vec<&'static OnDemandFont> {
    let needed = missing.iter().filter_map(|character| ON_DEMAND_FONTS.iter().position(|font| font.covers(u32::from(*character)))).collect::<std::collections::BTreeSet<_>>();
    needed.into_iter().map(|index| &ON_DEMAND_FONTS[index]).collect()
}

/// 🗂️ What a host knows about each on-demand font: it fetches what `want` returns and reports how that ended.
#[derive(Default)]
pub struct OnDemandFonts {
    states: BTreeMap<&'static str, OnDemandState>,
}

impl OnDemandFonts {
    pub fn state(&self, family: &str) -> OnDemandState {
        self.states.get(family).copied().unwrap_or_default()
    }

    pub fn want(&mut self, missing: &[char]) -> Vec<&'static OnDemandFont> {
        let fetch = needed_on_demand_fonts(missing).into_iter().filter(|font| self.state(font.family) == OnDemandState::Absent).collect::<Vec<_>>();
        for font in &fetch {
            self.states.insert(font.family, OnDemandState::Loading);
        }
        fetch
    }

    pub fn arrived(&mut self, family: &str, byte_size: u64, root: &str) -> OnDemandState {
        if let Some(font) = ON_DEMAND_FONTS.iter().find(|font| font.family == family) {
            if self.state(family) == OnDemandState::Loading {
                self.states.insert(font.family, if font.byte_size == byte_size && font.root == root { OnDemandState::Ready } else { OnDemandState::Changed });
            }
        }
        self.state(family)
    }

    pub fn unreachable(&mut self, family: &str) {
        if let Some(state) = self.states.get_mut(family).filter(|state| **state == OnDemandState::Loading) {
            *state = OnDemandState::Offline;
        }
    }

    pub fn retry(&mut self) {
        self.states.retain(|_, state| !matches!(state, OnDemandState::Offline | OnDemandState::Changed));
    }

    pub fn export_waits(&self, missing: &[char]) -> bool {
        needed_on_demand_fonts(missing).iter().any(|font| matches!(self.state(font.family), OnDemandState::Absent | OnDemandState::Loading))
    }

    /// 🔔️ One notice key per needed font that is not there.
    pub fn notices(&self, missing: &[char]) -> Vec<(&'static str, &'static str)> {
        needed_on_demand_fonts(missing)
            .iter()
            .filter_map(|font| {
                let key = match self.state(font.family) {
                    OnDemandState::Loading => "font.on-demand-loading",
                    OnDemandState::Offline => "font.on-demand-offline",
                    OnDemandState::Changed => "font.on-demand-changed",
                    OnDemandState::Absent | OnDemandState::Ready => return None,
                };
                Some((font.family, key))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
