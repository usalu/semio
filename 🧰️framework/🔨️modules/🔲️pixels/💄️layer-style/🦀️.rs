//! 💄️ Non-destructive styles of one layer: a drop shadow and an outline, computed from the layer's silhouette when it is composited.

/// 📏️ Largest magnitude of a shadow offset in canvas pixels.
pub const MAX_SHADOW_OFFSET: f64 = 1000.0;
/// 📏️ Largest blur radius of a shadow in canvas pixels; the Gaussian deviation is half of it.
pub const MAX_SHADOW_BLUR: f64 = 250.0;
/// 📏️ Smallest outline width in canvas pixels.
pub const MIN_OUTLINE_WIDTH: f64 = 0.5;
/// 📏️ Largest outline width in canvas pixels.
pub const MAX_OUTLINE_WIDTH: f64 = 250.0;

/// 🚫️ Why a layer style is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerStyleFault {
    Color,
    Opacity,
    Offset,
    Blur,
    Width,
    Member,
    Value,
}

impl LayerStyleFault {
    /// 🏷️ The stable notice code of the fault.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Color => "raster.style.color",
            Self::Opacity => "raster.style.opacity",
            Self::Offset => "raster.style.offset",
            Self::Blur => "raster.style.blur",
            Self::Width => "raster.style.width",
            Self::Member => "raster.style.member",
            Self::Value => "raster.style.value",
        }
    }
}

/// 🧭️ Which side of the silhouette edge an outline covers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum LayerOutlinePosition {
    #[default]
    Outside,
    Center,
    Inside,
}

impl LayerOutlinePosition {
    /// 📇️ Every position in the order pickers offer them.
    pub const ALL: [Self; 3] = [Self::Outside, Self::Center, Self::Inside];

    /// 🏷️ The wire name shared by every encoding.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Outside => "outside",
            Self::Center => "center",
            Self::Inside => "inside",
        }
    }

    /// 🔎️ The position of a wire name.
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|position| position.name() == name)
    }
}

/// 🌑️ A shadow of the silhouette, outline included, painted under the layer: colour `#rrggbb`, opacity 0 to 1, offset and blur radius in canvas pixels.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct LayerDropShadow {
    pub color: String,
    pub opacity: f64,
    pub offset_x: f64,
    pub offset_y: f64,
    pub blur: f64,
}

impl Default for LayerDropShadow {
    fn default() -> Self {
        Self { color: "#000000".into(), opacity: 0.5, offset_x: 4.0, offset_y: 4.0, blur: 8.0 }
    }
}

/// 🖊️ A line along the silhouette edge: colour `#rrggbbaa`, width in canvas pixels and the side it covers.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct LayerOutline {
    pub color: String,
    pub width: f64,
    pub position: LayerOutlinePosition,
}

impl Default for LayerOutline {
    fn default() -> Self {
        Self { color: "#000000ff".into(), width: 3.0, position: LayerOutlinePosition::Outside }
    }
}

/// 💄️ The styles of one layer. A style with neither member is stored as no style.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct LayerStyle {
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[dsl(block)]
    pub drop_shadow: Option<LayerDropShadow>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[dsl(block)]
    pub outline: Option<LayerOutline>,
}

/// 🎨️ Reads `#` followed by exactly `bytes` pairs of hex digits; missing channels are opaque.
pub fn parse_style_color(value: &str, bytes: usize) -> Result<[u8; 4], LayerStyleFault> {
    let digits = value.strip_prefix('#').filter(|digits| digits.len() == bytes * 2 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())).ok_or(LayerStyleFault::Color)?;
    let mut color = [255; 4];
    for (channel, slot) in color.iter_mut().enumerate().take(bytes) {
        *slot = u8::from_str_radix(&digits[channel * 2..channel * 2 + 2], 16).map_err(|_| LayerStyleFault::Color)?;
    }
    Ok(color)
}

impl LayerStyle {
    /// 🫥️ Whether the style paints nothing.
    pub fn is_empty(&self) -> bool {
        self.drop_shadow.is_none() && self.outline.is_none()
    }

    /// 📏️ Heap bytes a copy of the style owns, for retained clone accounting.
    pub fn heap_bytes(&self) -> usize {
        self.drop_shadow.as_ref().map_or(0, |shadow| shadow.color.len()) + self.outline.as_ref().map_or(0, |outline| outline.color.len())
    }

    /// 🎛️ `current` with one inspector member set from its text form. `dropShadow` and `outline` switch an effect on with its
    /// defaults or off; a member of an absent effect starts from the defaults. `None` means no style is left.
    pub fn edited(current: Option<&Self>, field: &str, value: &str) -> Result<Option<Self>, LayerStyleFault> {
        let mut style = current.cloned().unwrap_or_default();
        let number = || value.trim().parse::<f64>().ok().filter(|number| number.is_finite()).ok_or(LayerStyleFault::Value);
        let switch = || value.parse::<bool>().map_err(|_| LayerStyleFault::Value);
        match field {
            "dropShadow" => style.drop_shadow = switch()?.then(|| style.drop_shadow.take().unwrap_or_default()),
            "outline" => style.outline = switch()?.then(|| style.outline.take().unwrap_or_default()),
            "shadowColor" | "shadowOpacity" | "shadowOffsetX" | "shadowOffsetY" | "shadowBlur" => {
                let shadow = style.drop_shadow.get_or_insert_with(Default::default);
                match field {
                    "shadowColor" => shadow.color = value.trim().to_ascii_lowercase(),
                    "shadowOpacity" => shadow.opacity = number()?,
                    "shadowOffsetX" => shadow.offset_x = number()?,
                    "shadowOffsetY" => shadow.offset_y = number()?,
                    _ => shadow.blur = number()?,
                }
            }
            "outlineColor" | "outlineWidth" | "outlinePosition" => {
                let outline = style.outline.get_or_insert_with(Default::default);
                match field {
                    "outlineColor" => outline.color = value.trim().to_ascii_lowercase(),
                    "outlineWidth" => outline.width = number()?,
                    _ => outline.position = LayerOutlinePosition::parse(value).ok_or(LayerStyleFault::Value)?,
                }
            }
            _ => return Err(LayerStyleFault::Member),
        }
        style.validate()?;
        Ok((!style.is_empty()).then_some(style))
    }

    /// 🛡️ Admits the style or names the first offending member.
    pub fn validate(&self) -> Result<(), LayerStyleFault> {
        if let Some(shadow) = &self.drop_shadow {
            parse_style_color(&shadow.color, 3)?;
            if !(0.0..=1.0).contains(&shadow.opacity) {
                return Err(LayerStyleFault::Opacity);
            }
            if ![shadow.offset_x, shadow.offset_y].into_iter().all(|value| value.abs() <= MAX_SHADOW_OFFSET) {
                return Err(LayerStyleFault::Offset);
            }
            if !(0.0..=MAX_SHADOW_BLUR).contains(&shadow.blur) {
                return Err(LayerStyleFault::Blur);
            }
        }
        if let Some(outline) = &self.outline {
            parse_style_color(&outline.color, 4)?;
            if !(MIN_OUTLINE_WIDTH..=MAX_OUTLINE_WIDTH).contains(&outline.width) {
                return Err(LayerStyleFault::Width);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
