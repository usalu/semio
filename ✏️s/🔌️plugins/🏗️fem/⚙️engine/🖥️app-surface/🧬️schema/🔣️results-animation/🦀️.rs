//! ⏯️ Shared deformation playback transport of every FEM results window (2D and 3D).

/// 🔁️ How the deformation playback clock wraps when the phase leaves `0..=1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum FemLoopMode {
    #[default]
    #[dsl(key = "loop")]
    Loop,
    #[dsl(key = "pingPong")]
    PingPong,
    #[dsl(key = "once")]
    Once,
}

impl TryFrom<&str> for FemLoopMode {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "loop" => Ok(Self::Loop),
            "pingPong" => Ok(Self::PingPong),
            "once" => Ok(Self::Once),
            _ => Err("unknown FEM loop mode"),
        }
    }
}

/// 〰️ The curve the phase is read through before it scales the deformation: `Ramp` grows straight
/// from nothing to the full displacement, `Sine` swings the structure through both signs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum FemWaveform {
    #[default]
    #[dsl(key = "ramp")]
    Ramp,
    #[dsl(key = "sine")]
    Sine,
}

impl TryFrom<&str> for FemWaveform {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "ramp" => Ok(Self::Ramp),
            "sine" => Ok(Self::Sine),
            _ => Err("unknown FEM waveform"),
        }
    }
}

/// 🎛️ Durable playback settings of ONE results window; the phase, play/pause and direction of the clock are ephemeral and never stored here.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct FemPlaybackSettings {
    pub speed: f64,
    pub loop_mode: FemLoopMode,
    pub waveform: FemWaveform,
}

/// 🩹️ Sparse change of [`FemPlaybackSettings`]: exactly the settings an edit names. `speed` stays positive in every loop mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct FemPlaybackPatch {
    pub speed: Option<f64>,
    pub loop_mode: Option<FemLoopMode>,
    pub waveform: Option<FemWaveform>,
}

impl FemPlaybackPatch {
    /// 🧺️ The patch that sets every setting.
    pub fn replacing(settings: &FemPlaybackSettings) -> Self {
        Self { speed: Some(settings.speed), loop_mode: Some(settings.loop_mode), waveform: Some(settings.waveform) }
    }

    /// 🔎️ This patch reduced to the settings that differ from `base`.
    pub fn against(&self, base: &FemPlaybackSettings) -> Self {
        Self { speed: self.speed.filter(|value| *value != base.speed), loop_mode: self.loop_mode.filter(|value| *value != base.loop_mode), waveform: self.waveform.filter(|value| *value != base.waveform) }
    }

    /// 🫙️ Whether no setting is named.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// 🔄️ Swaps every named setting with the one `settings` holds, so the patch carries the replaced values.
    pub fn exchange(&mut self, settings: &mut FemPlaybackSettings) {
        if let Some(value) = self.speed.as_mut() { std::mem::swap(value, &mut settings.speed); }
        if let Some(value) = self.loop_mode.as_mut() { std::mem::swap(value, &mut settings.loop_mode); }
        if let Some(value) = self.waveform.as_mut() { std::mem::swap(value, &mut settings.waveform); }
    }

    /// ✍️ Writes every named setting into `settings`.
    pub fn apply_to(mut self, settings: &mut FemPlaybackSettings) {
        self.exchange(settings);
    }

    /// 🧲️ Folds a later patch over this one.
    pub fn absorb(&mut self, later: Self) {
        self.speed = later.speed.or(self.speed);
        self.loop_mode = later.loop_mode.or(self.loop_mode);
        self.waveform = later.waveform.or(self.waveform);
    }

    /// ↩️ The patch that restores `base` for every setting this one names.
    pub fn inverse(&self, base: &FemPlaybackSettings) -> Self {
        Self { speed: self.speed.map(|_| base.speed), loop_mode: self.loop_mode.map(|_| base.loop_mode), waveform: self.waveform.map(|_| base.waveform) }
    }
}

#[cfg(test)]
mod sparse_laws {
    use super::*;

    /// 🧫️ LAW: a sparse patch changes only what it names and its inverse restores the base.
    #[test]
    fn a_sparse_patch_keeps_the_unnamed_settings() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/sparse-playback.json")).unwrap();
        let read = |value: &serde_json::Value| semio_framework_pack_json::from_json_str::<FemPlaybackSettings>(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let (before, after) = (read(&fixture["before"]), read(&fixture["after"]));
        let patch = semio_framework_pack_json::from_json_str::<FemPlaybackPatch>(&fixture["patch"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut settings = before;
        patch.apply_to(&mut settings);
        assert_eq!(settings, after);
        patch.inverse(&before).apply_to(&mut settings);
        assert_eq!(settings, before);
    }
}
