//! 🖱️ Interaction options: the pick granularity and targets, the section plane and cap, the sub-element style, the highlight and the modelling options with their lane codecs. See [`super`].

use super::*;

//#region 🔖️Interaction
string_enum! {
    /// 🔬️ The only granularity hover and selection reach.
    World3dPickGranularity { Shape => "shape", Face => "face", Edge => "edge", Vertex => "vertex" }
}

/// 🎯️ The sub-element kinds hover and selection may reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct World3dPickTargets {
    pub mesh: bool,
    pub face: bool,
    pub edge: bool,
    pub vertex: bool,
}

impl World3dPickGranularity {
    /// 🏹️ The targets a filter admits; no filter admits all of them.
    pub fn targets(filter: Option<Self>) -> World3dPickTargets {
        match filter {
            None => World3dPickTargets { mesh: true, face: true, edge: true, vertex: true },
            Some(filter) => World3dPickTargets { mesh: filter == Self::Shape, face: filter == Self::Face, edge: filter == Self::Edge, vertex: filter == Self::Vertex },
        }
    }
}

/// 🎨 A validated, authored six-digit RGB color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct World3dCapColor([u8; 7]);

impl World3dCapColor {
    pub fn parse(value: &str) -> Option<Self> {
        let bytes: [u8; 7] = value.as_bytes().try_into().ok()?;
        (bytes[0] == b'#' && bytes[1..].iter().all(u8::is_ascii_hexdigit)).then_some(Self(bytes))
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).expect("validated ASCII color")
    }

    pub fn rgba(self) -> [f32; 4] {
        let text = self.as_str();
        let channel = |start| u8::from_str_radix(&text[start..start + 2], 16).expect("validated hex color") as f32 / 255.0;
        [channel(1), channel(3), channel(5), 1.0]
    }
}

impl Serialize for World3dCapColor {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for World3dCapColor {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Self::parse(&value).ok_or_else(|| serde::de::Error::custom("expected #RRGGBB"))
    }
}

fn deserialize_cap_color<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<World3dCapColor>, D::Error> {
    World3dCapColor::deserialize(deserializer).map(Some)
}

fn deserialize_cap_opacity<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<f64>, D::Error> {
    let value = f64::deserialize(deserializer)?;
    if !(0.0..=1.0).contains(&value) { return Err(serde::de::Error::custom("cap opacity must be within 0..1")); }
    Ok(Some(value))
}

impl ToValue for World3dCapColor {
    fn to_value(&self) -> DslValue { DslValue::String(self.as_str().to_string()) }
}

impl FromValue for World3dCapColor {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        Self::parse(&String::from_value(value)?).ok_or_else(|| refuse("expected #RRGGBB"))
    }
}

/// ✂️ How a section plane closes the cut.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct World3dSectionCap {
    #[serde(default)]
    pub tone: World3dTone,
    #[serde(default, deserialize_with = "deserialize_cap_color", skip_serializing_if = "Option::is_none")]
    pub color: Option<World3dCapColor>,
    #[serde(default, deserialize_with = "deserialize_cap_opacity", skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
}

/// 📑️ A section plane through `origin`; geometry on the side `normal` points to is removed. `cap` closes the cut with a solid face.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct World3dSection {
    pub origin: World3dVec3,
    pub normal: World3dVec3,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cap: Option<World3dSectionCap>,
}

impl World3dSection {
    pub fn new(origin: World3dVec3, normal: World3dVec3) -> Self {
        Self { origin, normal, cap: None }
    }

    pub fn capped(mut self, tone: World3dTone) -> Self {
        self.cap = Some(World3dSectionCap { tone, color: None, opacity: None });
        self
    }

    pub fn capped_color(mut self, color: Option<&str>) -> Self {
        if let Some(cap) = &mut self.cap { cap.color = color.and_then(World3dCapColor::parse); }
        self
    }

    pub fn capped_opacity(mut self, opacity: Option<f64>) -> Self {
        if let Some(cap) = &mut self.cap { cap.opacity = opacity; }
        self
    }

    pub fn validate(&self) -> Result<(), ValueError> {
        vec3_finite(&self.origin, "origin")?;
        vec3_nonzero(&self.normal, "normal")?;
        if self.cap.is_some_and(|cap| cap.opacity.is_some_and(|value| !(0.0..=1.0).contains(&value))) { return Err(refuse("cap opacity must be within 0..1")); }
        Ok(())
    }

    /// 📎️ The plane `[nx, ny, nz, constant]` in three.js clipping convention (negative signed distance is clipped), removing the side `normal` points to.
    pub fn clip_plane(&self) -> [f64; 4] {
        let unit = self.unit_normal();
        let constant = unit[0] * self.origin[0] + unit[1] * self.origin[1] + unit[2] * self.origin[2];
        [-unit[0], -unit[1], -unit[2], constant]
    }
}

impl ToValue for World3dSectionCap {
    fn to_value(&self) -> DslValue {
        let mut entries = Vec::new();
        push(&mut entries, "tone", &self.tone);
        push_option(&mut entries, "color", &self.color);
        push_option(&mut entries, "opacity", &self.opacity);
        DslValue::Object(entries)
    }
}

impl FromValue for World3dSectionCap {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let mut fields = Fields::read(value, &["tone", "color", "opacity"])?;
        let cap = Self { tone: fields.or("tone", World3dTone::Neutral)?, color: fields.option("color")?, opacity: fields.option("opacity")? };
        if cap.opacity.is_some_and(|value| !(0.0..=1.0).contains(&value)) { return Err(refuse("cap opacity must be within 0..1")); }
        Ok(cap)
    }
}

impl ToValue for World3dSection {
    fn to_value(&self) -> DslValue {
        let mut entries = Vec::new();
        push(&mut entries, "origin", &self.origin);
        push(&mut entries, "normal", &self.normal);
        push_option(&mut entries, "cap", &self.cap);
        DslValue::Object(entries)
    }
}

impl FromValue for World3dSection {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let mut fields = Fields::read(value, &["origin", "normal", "cap"])?;
        let section = Self { origin: fields.require("origin")?, normal: fields.require("normal")?, cap: fields.option("cap")? };
        section.validate()?;
        Ok(section)
    }
}

/// 🖌️ Hover and selection tokens of one sub-element granularity; an absent token keeps the theme default (secondary for hover, primary for selection).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct World3dSubElementStyle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hover: Option<World3dTone>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected: Option<World3dTone>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width_px: Option<f64>,
}

impl World3dSubElementStyle {
    pub fn validate(&self) -> Result<(), ValueError> {
        match self.width_px {
            Some(width) if !width.is_finite() || !(1.0..=8.0).contains(&width) => Err(refuse("widthPx must be within 1..8")),
            _ => Ok(()),
        }
    }
}

impl ToValue for World3dSubElementStyle {
    fn to_value(&self) -> DslValue {
        let mut entries = Vec::new();
        push_option(&mut entries, "hover", &self.hover);
        push_option(&mut entries, "selected", &self.selected);
        push_option(&mut entries, "widthPx", &self.width_px);
        DslValue::Object(entries)
    }
}

impl FromValue for World3dSubElementStyle {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let mut fields = Fields::read(value, &["hover", "selected", "widthPx"])?;
        let style = Self { hover: fields.option("hover")?, selected: fields.option("selected")?, width_px: fields.option("widthPx")? };
        style.validate()?;
        Ok(style)
    }
}

/// 🖍️ Sub-element highlight tokens per granularity, resolved through the theme so every theme and dark mode customises them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct World3dHighlight {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<World3dSubElementStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge: Option<World3dSubElementStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertex: Option<World3dSubElementStyle>,
}

impl ToValue for World3dHighlight {
    fn to_value(&self) -> DslValue {
        let mut entries = Vec::new();
        push_option(&mut entries, "face", &self.face);
        push_option(&mut entries, "edge", &self.edge);
        push_option(&mut entries, "vertex", &self.vertex);
        DslValue::Object(entries)
    }
}

impl FromValue for World3dHighlight {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let mut fields = Fields::read(value, &["face", "edge", "vertex"])?;
        Ok(Self { face: fields.option("face")?, edge: fields.option("edge")?, vertex: fields.option("vertex")? })
    }
}

/// ⚙️ The scene options of a modelling viewport: pick granularity filter, section plane and highlight tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct World3dModellingOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick_filter: Option<World3dPickGranularity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<World3dSection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highlight: Option<World3dHighlight>,
}

impl World3dModellingOptions {
    pub fn validate(&self) -> Result<(), ValueError> {
        if let Some(section) = &self.section {
            section.validate().map_err(|error| error.under("section"))?;
        }
        Ok(())
    }
}

impl ToValue for World3dModellingOptions {
    fn to_value(&self) -> DslValue {
        let mut entries = Vec::new();
        push_option(&mut entries, "pickFilter", &self.pick_filter);
        push_option(&mut entries, "section", &self.section);
        push_option(&mut entries, "highlight", &self.highlight);
        DslValue::Object(entries)
    }
}

impl FromValue for World3dModellingOptions {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let mut fields = Fields::read(value, &["pickFilter", "section", "highlight"])?;
        let options = Self { pick_filter: fields.option("pickFilter")?, section: fields.option("section")?, highlight: fields.option("highlight")? };
        options.validate()?;
        Ok(options)
    }
}
//#endregion 🔖️Interaction
