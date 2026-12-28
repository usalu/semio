//! 🔗️ Localized worksheet hyperlink previews and source-bound external link controls.

use crate::worksheet_pin::open_link;
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{AppRenderOperationContext, Buildable, BuiltNode, HasBase, PluginAssemblyError, UiLabel, UiText};
use std::fmt::Write;

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{inferences::{hyperlink::{self, Area, Target}, workbook::{PreparedWorksheet, WorksheetVisibility}}, snapshot::XlsxSnapshot, vocabulary::column_letter};
use semio_ui_locale::Locale;

/// 🪪️ A committed viewer revision and the worksheet window publishing a clickable link.
pub struct LinkActionOrigin<'a> {
    controller: &'a str,
    window: &'a str,
    instance: u32,
    revision: String,
}

impl<'a> LinkActionOrigin<'a> {
    pub fn from_render(controller: &'a str, window: Option<&'a str>, operation: Option<AppRenderOperationContext>) -> Option<Self> {
        let operation = operation?;
        Self::for_revision(controller, window?, operation.app_instance_id, operation.canonical_base_revision)
    }

    pub(super) fn for_revision(controller: &'a str, window: &'a str, instance: u32, revision: [u8; 32]) -> Option<Self> {
        if window.is_empty() || window.len() > 256 || window.chars().any(char::is_control) { return None; }
        let mut canonical = String::with_capacity(64);
        for byte in revision {
            write!(&mut canonical, "{byte:02x}").ok()?;
        }
        Some(Self { controller, window, instance, revision: canonical })
    }
}

pub(super) struct LinkPreviews<'a> { inner: hyperlink::LinkPreviews<'a>, pub(super) incomplete: bool }
impl LinkPreviews<'_> {
    pub(super) fn len(&self) -> usize { self.inner.len() }
    pub(super) fn captions(&self, locale: Locale) -> impl Iterator<Item = String> + '_ {
        self.inner.items.iter().map(move |(area, _, target)| caption(*area, target, locale))
    }
    pub(super) fn actions(&self, sheet: &str, name: &str) -> impl Iterator<Item = (usize, Area, &str)> + '_ {
        let valid = [sheet, name].iter().all(|text| !text.is_empty() && text.len() <= 256 && !text.chars().any(char::is_control));
        self.inner.items.iter().enumerate().filter_map(move |(index, (area, source, target))| {
            (valid && matches!(target, Target::External(url, None) if ui::is_external_link(url))).then_some((index, *area, *source))
        })
    }
}

pub(super) fn open_control(origin: &LinkActionOrigin<'_>, index: usize, area: Area, source: &str, sheet: &str, name: &str, locale: Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let bad = || PluginAssemblyError::new("xlsx.link-control", "worksheet link control exceeds the UI bound");
    let mut args = ui::UiMapBuilder::try_new().ok_or_else(bad)?;
    args.try_insert("instance".into(), ui::UiValue::Number(f64::from(origin.instance))).map_err(|_| bad())?;
    for (key, value) in [("revision", origin.revision.as_str()), ("window", origin.window), ("sheet", sheet), ("sheetName", name), ("source", source)] {
        let text = UiText::try_from_str(value).ok_or_else(bad)?;
        args.try_insert(key.into(), ui::UiValue::Text(text)).map_err(|_| bad())?;
    }
    let label = match locale {
        Locale::En => format!("Open external link at {}", address(area)),
        Locale::De => format!("Externen Link bei {} öffnen", address(area)),
    };
    let action = ui::ActionId::try_v1(origin.controller, open_link::ACTION).ok_or_else(bad)?;
    ui::button(UiLabel(UiText::clipped(&label))).icon(UiText::clipped("external-link"))
        .try_id(format!("xlsx-open-link-{index}")).map_err(|_| bad())?
        .try_on_with(ui::Trigger::Activate, action, ui::UiValue::Map(args.finish())).map_err(|_| bad())?
        .try_build().map_err(|_| bad())
}

pub(super) fn previews<'a>(document: &'a XlsxSnapshot, sheet: &'a PreparedWorksheet<'_>, rows: &WorksheetVisibility, columns: &WorksheetVisibility) -> LinkPreviews<'a> {
    let inner = hyperlink::previews(document, sheet, rows, columns);
    LinkPreviews { incomplete: inner.incomplete, inner }
}

fn display(value: &str) -> String {
    let mut result = String::new();
    for character in value.chars() {
        let character = if character.is_control() || matches!(character, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') { '\u{fffd}' } else { character };
        if result.len() + character.len_utf8() > 144 { result.push('…'); break; }
        result.push(character);
    }
    result
}

fn address((first, last): Area) -> String {
    let reference = |(row, column)| format!("{}{row}", column_letter(column));
    if first == last { reference(first) } else { format!("{}:{}", reference(first), reference(last)) }
}

fn caption(area: Area, target: &Target<'_>, locale: Locale) -> String {
    let address = address(area);
    match (locale, target) {
        (Locale::En, Target::Workbook(location)) => format!("Workbook link at {address} → {}", display(location)),
        (Locale::De, Target::Workbook(location)) => format!("Arbeitsmappenlink bei {address} → {}", display(location)),
        (Locale::En, Target::External(url, location)) => format!("External link at {address} → {}{}", display(url), anchor(*location)),
        (Locale::De, Target::External(url, location)) => format!("Externer Link bei {address} → {}{}", display(url), anchor(*location)),
        (Locale::En, Target::Unavailable) => format!("Link target unavailable at {address}"),
        (Locale::De, Target::Unavailable) => format!("Linkziel bei {address} nicht verfügbar"),
    }
}

fn anchor(location: Option<&str>) -> String {
    location.map_or_else(String::new, |location| format!(" · {}", display(location)))
}
