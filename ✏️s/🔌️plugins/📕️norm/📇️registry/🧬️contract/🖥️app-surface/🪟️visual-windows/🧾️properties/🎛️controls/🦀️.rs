//! 🎛️ Typed controls of the norm inspector: unit tables, locale-aware number parsing and one control per field kind. See [`super`].

use super::scalar_text;
use crate::*;

//#region 📏️Units
/// 📏️ A stored unit shown in a presentation unit of its family: `display = stored * factor`.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitDisplay {
    pub stored: UnitId,
    pub si: String,
    pub symbol: String,
    pub factor: f64,
}

impl UnitDisplay {
    /// 📏️ `stored` shown in `shown`; units of another family or with an offset (°C) stay in the stored unit.
    pub fn between(stored: UnitId, shown: UnitId) -> Self {
        let shown = if shown.family() == stored.family() && shown.offset() == 0.0 && stored.offset() == 0.0 { shown } else { stored };
        Self { stored, si: stored.symbol().to_owned(), symbol: if shown == UnitId::One { String::new() } else { shown.symbol().to_owned() }, factor: stored.factor() / shown.factor() }
    }

    /// 📏️ A dimensionless value: no symbol, no scaling.
    pub fn plain() -> Self {
        Self::between(UnitId::One, UnitId::One)
    }

    /// 📏️ The unit a field spec shows under `system`: quantities, angles (degrees), percent and ratios; `None` for non-numeric kinds.
    pub fn of_spec(spec: &FieldSpec, system: UnitSystem) -> Option<Self> {
        match spec.kind {
            FieldKind::Quantity { stored, .. } => Some(Self::between(stored, spec.display_unit(system).unwrap_or(stored))),
            FieldKind::Angle => Some(Self::between(UnitId::Radian, UnitId::Degree)),
            FieldKind::Percent => Some(Self::between(UnitId::Percent, UnitId::Percent)),
            FieldKind::Ratio => Some(Self::plain()),
            _ => None,
        }
    }
}
//#endregion 📏️Units

//#region 🔢️Numbers
fn separators(locale: Locale) -> (char, char) {
    match locale {
        Locale::En => ('.', ','),
        Locale::De => (',', '.'),
    }
}

/// 🔢️ Fixed-precision number text in the locale's decimal separator, trailing zeros trimmed.
pub fn format_number(value: f64, precision: u16, locale: Locale) -> String {
    let fixed = format!("{value:.*}", precision as usize);
    let trimmed = if fixed.contains('.') { fixed.trim_end_matches('0').trim_end_matches('.').to_string() } else { fixed };
    let trimmed = if trimmed == "-0" { "0".into() } else { trimmed };
    trimmed.replace('.', &separators(locale).0.to_string())
}

/// 🔢️ Parses locale number text: with both separators the last is the decimal mark; a repeated one groups; a lone one decimals unless it is the locale's grouping mark in a `1,234` pattern.
pub fn parse_number(text: &str, locale: Locale) -> Option<f64> {
    let (decimal, group) = separators(locale);
    let clean: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let dot = clean.matches('.').count();
    let comma = clean.matches(',').count();
    let decimal_mark = match (dot, comma) {
        (0, 0) => None,
        (_, 0) if dot == 1 => Some('.'),
        (0, _) if comma == 1 => Some(','),
        (_, _) if dot > 0 && comma > 0 => clean.rfind(['.', ',']).and_then(|index| clean[index..].chars().next()),
        _ => None,
    };
    let decimal_mark = decimal_mark.filter(|mark| {
        let index = clean.rfind(*mark).unwrap_or(0);
        let grouping = *mark == group && *mark != decimal && dot + comma == 1 && clean.len() - index - 1 == 3 && index <= 3;
        !grouping
    });
    let digits: String = clean
        .chars()
        .filter_map(|c| match c {
            '.' | ',' => None,
            other => Some(other),
        })
        .collect();
    let parsed = match decimal_mark {
        Some(mark) => {
            let index = clean.rfind(mark)?;
            let tail: String = clean[index + 1..].chars().filter(|c| *c != '.' && *c != ',').collect();
            let head: String = clean[..index].chars().filter(|c| *c != '.' && *c != ',').collect();
            format!("{head}.{tail}")
        }
        None => digits,
    };
    parsed.parse::<f64>().ok().filter(|value| value.is_finite())
}

/// ⚠️ Why a typed quantity could not be taken.
#[derive(Clone, Debug, PartialEq)]
pub enum QuantityIssue {
    Empty,
    NotANumber,
    UnknownUnit(String),
}

/// 📥️ Parses `1,5 mm` / `1.5` in `display`'s unit family to a SI value; a bare number is read in the display unit.
pub fn parse_quantity(text: &str, display: &UnitDisplay, locale: Locale) -> Result<f64, QuantityIssue> {
    let text = text.trim();
    if text.is_empty() {
        return Err(QuantityIssue::Empty);
    }
    let split = text.char_indices().find(|(_, c)| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '+' | '-' | 'e' | 'E' | ' ' | '\u{a0}'))).map(|(index, _)| index).unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let unit = unit.trim();
    let value = parse_number(number, locale).ok_or(QuantityIssue::NotANumber)?;
    if unit.is_empty() || unit == display.symbol {
        return Ok(value / display.factor);
    }
    if unit == display.si {
        return Ok(value);
    }
    let typed = UnitId::lookup(unit).ok_or_else(|| QuantityIssue::UnknownUnit(unit.into()))?;
    typed.convert(value, display.stored).map_err(|_| QuantityIssue::UnknownUnit(unit.into()))
}

/// 📤️ `1,5 mm` for a SI value in `display`'s unit and the locale's decimal separator.
pub fn format_quantity_text(si_value: f64, display: &UnitDisplay, precision: u16, locale: Locale) -> String {
    let number = format_number(si_value * display.factor, precision, locale);
    if display.symbol.is_empty() {
        number
    } else {
        format!("{number} {}", display.symbol)
    }
}
//#endregion 🔢️Numbers

//#region 🧾️FieldView
/// 🧾️ One selectable option of a choice or entity-reference field.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldOption {
    pub value: String,
    pub label: String,
}

/// 🧾️ What a field is, which decides its control.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldControl {
    Quantity { unit: UnitDisplay },
    Int,
    Toggle,
    Choice(Vec<FieldOption>),
    EntityRef { to: String, options: Vec<FieldOption> },
    Text,
}

/// 🏷️ National-annex parameter badge: the NDP symbol, its clause and the annex default in the stored unit.
#[derive(Clone, Debug, PartialEq)]
pub struct NdpBadge {
    pub symbol: String,
    pub clause: ClauseRef,
    pub default: Option<f64>,
}

/// 🗃️ A field edited over several rows at once: the collection, the selected row ids and the field name; its controls raise one `setFields` bundle instead of one `setField`.
#[derive(Clone, Debug, PartialEq)]
pub struct BulkTarget {
    pub collection: String,
    pub ids: Vec<String>,
    pub field: String,
}

/// 🧾️ Everything the inspector needs to draw and validate one field.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldView {
    pub path: String,
    pub label: String,
    pub help: Option<String>,
    pub control: FieldControl,
    pub read_only: bool,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub step: Option<f64>,
    pub precision: u16,
    pub ndp: Option<NdpBadge>,
    pub clause: Option<ClauseRef>,
    pub bulk: Option<BulkTarget>,
}

impl FieldView {
    pub fn new(path: impl Into<String>, label: impl Into<String>, control: FieldControl) -> Self {
        Self { path: path.into(), label: label.into(), help: None, control, read_only: false, range: None, soft_range: None, step: None, precision: 3, ndp: None, clause: None, bulk: None }
    }

    /// 🎛️ The action the controls of this field raise: `setField` for one row, `setFields` for a bulk edit.
    pub fn verb(&self) -> &'static str {
        if self.bulk.is_some() { "setFields" } else { "setField" }
    }

    /// 🎛️ The fixed arguments of [`Self::verb`]; the control adds the new `value`. A bulk edit names the collection, the row ids (one per line) and the field, which the command bridge expands to one write per row.
    pub fn args(&self) -> UiAssemblyResult<UiValue> {
        action_args_map(self.fixed_args()?)
    }

    /// 🎯️ [`Self::args`] with the picked `value`, for a row that commits on a click instead of a control that adds its own value.
    pub fn args_with(&self, value: &str) -> UiAssemblyResult<UiValue> {
        let mut args = self.fixed_args()?;
        args.push(("value", ui_value_text(value)?));
        action_args_map(args)
    }

    fn fixed_args(&self) -> UiAssemblyResult<Vec<(&'static str, UiValue)>> {
        Ok(match &self.bulk {
            None => vec![("path", ui_value_text(&self.path)?)],
            Some(target) => vec![("collection", ui_value_text(&target.collection)?), ("ids", ui_value_text(target.ids.join("\n"))?), ("field", ui_value_text(&target.field)?)],
        })
    }

    /// 🚧️ Localized refusal naming the hard range in display units.
    pub fn refusal(&self, locale: Locale) -> Option<String> {
        let (low, high) = self.range?;
        let unit = match &self.control {
            FieldControl::Quantity { unit } => unit.clone(),
            _ => UnitDisplay::plain(),
        };
        let bounds = format!("{} … {}", format_quantity_text(low, &unit, self.precision, locale), format_quantity_text(high, &unit, self.precision, locale));
        Some(format!("{} {bounds}", chrome("Out of range, allowed:", "Außerhalb des Bereichs, zulässig:", locale)))
    }

    /// 🚧️ The refusal when `si` leaves the hard range.
    pub fn violation(&self, si: f64, locale: Locale) -> Option<String> {
        let (low, high) = self.range?;
        (si < low || si > high).then(|| self.refusal(locale)).flatten()
    }

    /// 🏷️ Label with its unit suffix: the accessible name of the control.
    pub fn labelled(&self) -> String {
        match &self.control {
            FieldControl::Quantity { unit } if !unit.symbol.is_empty() => format!("{} ({})", self.label, unit.symbol),
            _ => self.label.clone(),
        }
    }
}
//#endregion 🧾️FieldView

//#region 🎛️Controls
fn limits_of(field: &FieldView, locale: Locale) -> Option<ui::UiNumberLimits> {
    let (low, high) = field.range?;
    let refusal = field.refusal(locale).and_then(|text| norm_ui_label(text).ok());
    Some(ui::UiNumberLimits {
        min: Some(ui::UiNumberBound { value: low, exclusive: false, refusal: refusal.clone() }),
        max: Some(ui::UiNumberBound { value: high, exclusive: false, refusal }),
    })
}

fn built(node: impl Into<BuiltNode>) -> BuiltNode {
    node.into()
}

fn finish<B: HasBase + Into<BuiltNode>>(builder: B, name: &str) -> UiAssemblyResult<BuiltNode> {
    let builder = builder.try_label(name).map_err(|_| ui_error("ui.node.label"))?;
    Ok(built(builder))
}

fn number_input(field: &FieldView, si: Option<f64>, unit: &UnitDisplay, row_id: &str, controller_id: &'static str, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut input = ui::input(InputKind::Number).try_id(format!("{row_id}.input")).map_err(|_| ui_error("ui.node.id"))?.display_factor(unit.factor).precision(field.precision).placeholder(norm_ui_label(chrome("empty", "leer", locale))?);
    if let Some(step) = field.step {
        input = input.step(step);
    }
    if let Some((low, high)) = field.range {
        input = input.min(low).max(high);
    }
    if let Some(limits) = limits_of(field, locale) {
        input = input.limits(limits);
    }
    if let Some(value) = si {
        input = input.number(value);
    }
    let input = input.commit(ui_text("blur")?).draft_target(ui_text(&field.path)?);
    finish(bind_on(input, Trigger::Commit, controller_id, field.verb(), field.args()?)?, &field.labelled())
}

fn slider(field: &FieldView, si: f64, unit: &UnitDisplay, row_id: &str, controller_id: &'static str, locale: Locale) -> UiAssemblyResult<Option<BuiltNode>> {
    let Some((low, high)) = field.soft_range else { return Ok(None) };
    let step = field.step.unwrap_or((high - low) / 100.0);
    let mut slider = ui::slider(si).min(low).max(high).step(step).precision(field.precision).display_factor(unit.factor).display_unit(ui_text(&unit.symbol)?).unit(ui_text(&unit.si)?);
    if let Some(limits) = limits_of(field, locale) {
        slider = slider.limits(limits);
    }
    for index in 0..16 {
        let snap = low + index as f64 * step * 10.0;
        if snap > high {
            break;
        }
        slider = match slider.try_snap(snap) {
            Ok(next) => next,
            Err(same) => {
                slider = same;
                break;
            }
        };
    }
    let slider = slider.try_id(format!("{row_id}.slider")).map_err(|_| ui_error("ui.node.id"))?;
    finish(bind_change(slider, controller_id, field.verb(), field.args()?)?, &field.labelled()).map(Some)
}

/// 🔽️ The entries a select shows for `options` and the options it has no room for: a select is a fixed list of [`REFERENCE_SELECT_ITEMS_MAX`](semio_plugin::REFERENCE_SELECT_ITEMS_MAX) entries on the wire, and the stored value keeps one of them even when no option names it.
pub fn select_entries<'a>(options: &'a [FieldOption], current: &'a str) -> (Vec<(&'a str, &'a str)>, usize) {
    let entry = |option: &'a FieldOption| (option.value.as_str(), option.label.as_str());
    let mut entries: Vec<(&str, &str)> = options.iter().take(semio_plugin::REFERENCE_SELECT_ITEMS_MAX).map(entry).collect();
    if !current.is_empty() && entries.iter().all(|(value, _)| *value != current) {
        entries.truncate(semio_plugin::REFERENCE_SELECT_ITEMS_MAX - 1);
        entries.push(options.iter().find(|option| option.value == current).map_or((current, current), entry));
    }
    let missing = options.iter().filter(|option| entries.iter().all(|(value, _)| *value != option.value)).count();
    (entries, missing)
}

/// 🔑️ The key of the list a picker opens when a select has no room for its options.
pub fn choice_list_key(row_id: &str) -> String {
    format!("{row_id}.choices")
}

/// 🪟️ Whether the host can open the list of the row `row_id` from where the render stands: it addresses a list by its window path, which a view context carries up to [`VIEW_CONTEXT_IDENTIFIER_CHARS`](semio_plugin::VIEW_CONTEXT_IDENTIFIER_CHARS) characters.
fn list_opens(row_id: &str, windows: &TreeWindows<'_>) -> bool {
    windows.path_of(&choice_list_key(row_id)).chars().count() <= semio_plugin::VIEW_CONTEXT_IDENTIFIER_CHARS
}

/// 📜️ Whether the picker of `field` is a windowed list of tree rows instead of a select, so its row carries it as a child row.
pub fn opens_choice_list(field: &FieldView, value: &semio_framework_value::DslValue, row_id: &str, windows: &TreeWindows<'_>) -> bool {
    let (FieldControl::Choice(options) | FieldControl::EntityRef { options, .. }) = &field.control else { return false };
    !field.read_only && select_entries(options, &scalar_text(value)).1 > 0 && list_opens(row_id, windows)
}

/// 🎚️ The control of a picker: a select while every option fits it, otherwise the framework's windowed list over all of them. A list the host cannot address stays a select, followed by a row that says how many options are missing.
fn picker(current: &str, options: &[FieldOption], row_id: &str, field: &FieldView, controller_id: &'static str, locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<Vec<BuiltNode>> {
    let name = field.labelled();
    let (entries, missing) = select_entries(options, current);
    if missing > 0 && list_opens(row_id, windows) {
        let label = norm_ui_label(format!("{name} · {} {}", options.len(), chrome("choices", "Auswahlmöglichkeiten", locale)))?;
        let rows: Vec<(String, String)> = options.iter().map(|option| (option.value.clone(), option.label.clone())).collect();
        return Ok(vec![semio_plugin::reference_picker_item(windows, &choice_list_key(row_id), label, current, &rows, |value| norm_action(controller_id, field.verb(), Some(field.args_with(value)?)))?]);
    }
    let mut select = ui::select(ui_text(current)?).try_id(format!("{row_id}.select")).map_err(|_| ui_error("ui.node.id"))?;
    for (value, label) in entries {
        select = select.try_item(ui_text(value)?, norm_ui_label(label)?).map_err(|_| ui_error("ui.select.item"))?;
    }
    let mut nodes = vec![finish(bind_change(select, controller_id, field.verb(), field.args()?)?, &name)?];
    if missing > 0 {
        let label = format!("{}: {missing}", chrome("Choices not shown", "Nicht gezeigte Auswahlmöglichkeiten", locale));
        let reason = chrome("The ids of the enclosing rows are too long to open the full list. Shorten them to reach every choice.", "Die Kennungen der umgebenden Zeilen sind zu lang, um die ganze Liste zu öffnen. Kürzere Kennungen machen jede Auswahl erreichbar.", locale);
        nodes.push(tree_item_desc(format!("{row_id}.missing"), norm_ui_label(label)?, Some(reason))?);
    }
    Ok(nodes)
}

/// 🔤️ The label a picker shows for the current `value`, whether the leaf stores text, a number or a yes/no value; `None` for an unset leaf, a value no option names and every other control.
pub fn picked_label(field: &FieldView, value: &semio_framework_value::DslValue) -> Option<String> {
    let (FieldControl::Choice(options) | FieldControl::EntityRef { options, .. }) = &field.control else { return None };
    let token = scalar_text(value);
    options.iter().find(|option| !token.is_empty() && option.value == token).map(|option| option.label.clone())
}

fn readonly_value(field: &FieldView, value: &semio_framework_value::DslValue, locale: Locale) -> String {
    use semio_framework_value::DslValue;
    if let Some(label) = picked_label(field, value) {
        return label;
    }
    match (&field.control, value) {
        (_, DslValue::Null) if field.bulk.is_some() => mixed_label(matches!(locale, Locale::De)).to_owned(),
        (_, DslValue::Null) => chrome("empty", "leer", locale),
        (FieldControl::Quantity { unit }, DslValue::Number(number)) => format_quantity_text(number.as_f64(), unit, field.precision, locale),
        (FieldControl::Int, DslValue::Number(number)) => format_number(number.as_f64(), 0, locale),
        (_, DslValue::String(raw)) => raw.clone(),
        (_, DslValue::Bool(on)) => if *on { chrome("Yes", "Ja", locale) } else { chrome("No", "Nein", locale) },
        (_, DslValue::Number(number)) => format_number(number.as_f64(), field.precision, locale),
        _ => chrome("empty", "leer", locale),
    }
}

/// 🎛️ The controls of one field row for its current document value (several for a slider-backed quantity); `windows` are the tree windows of the body the row stands in, which a long picker opens its list through.
pub fn field_controls(field: &FieldView, value: &semio_framework_value::DslValue, row_id: &str, controller_id: &'static str, locale: Locale, windows: &TreeWindows<'_>) -> UiAssemblyResult<Vec<BuiltNode>> {
    use semio_framework_value::DslValue;
    if field.read_only {
        return Ok(vec![tree_item_desc(format!("{row_id}.readonly"), norm_ui_label(chrome("Read only", "Schreibgeschützt", locale))?, Some(readonly_value(field, value, locale)))?]);
    }
    let name = field.labelled();
    let mut nodes = Vec::new();
    match (&field.control, value) {
        (FieldControl::Quantity { unit }, value) => {
            let si = match value {
                DslValue::Number(number) => Some(number.as_f64()),
                _ => None,
            };
            if let Some(value) = si {
                if let Some(slider) = slider(field, value, unit, row_id, controller_id, locale)? {
                    nodes.push(slider);
                }
            }
            nodes.push(number_input(field, si, unit, row_id, controller_id, locale)?);
        }
        (FieldControl::Int, value) => {
            let current = if let DslValue::Number(number) = value { number.as_f64() } else { 0.0 };
            let mut stepper = ui::number_stepper(current).step(field.step.unwrap_or(1.0)).precision(0);
            if let Some((low, high)) = field.range {
                stepper = stepper.min(low).max(high);
            }
            let stepper = stepper.try_id(format!("{row_id}.stepper")).map_err(|_| ui_error("ui.node.id"))?;
            nodes.push(finish(bind_change(stepper, controller_id, field.verb(), field.args()?)?, &name)?);
        }
        (FieldControl::Toggle, value) => {
            let on = matches!(value, DslValue::Bool(true));
            let toggle = ui::toggle(on).appearance(ui::ToggleAppearance::Checkbox).text(norm_ui_label(&field.label)?).try_id(format!("{row_id}.toggle")).map_err(|_| ui_error("ui.node.id"))?;
            nodes.push(finish(bind_change(toggle, controller_id, field.verb(), field.args()?)?, &name)?);
        }
        (FieldControl::Choice(options), value) | (FieldControl::EntityRef { options, .. }, value) => {
            nodes.extend(picker(&scalar_text(value), options, row_id, field, controller_id, locale, windows)?);
        }
        (FieldControl::Text, value) => {
            let current = if let DslValue::String(raw) = value { raw.as_str() } else { "" };
            let input = ui::input(InputKind::Text).value(ui_text(current)?).placeholder(norm_ui_label(chrome("empty", "leer", locale))?).commit(ui_text("blur")?).try_id(format!("{row_id}.input")).map_err(|_| ui_error("ui.node.id"))?;
            nodes.push(finish(bind_on(input, Trigger::Commit, controller_id, field.verb(), field.args()?)?, &name)?);
        }
    }
    Ok(nodes)
}
//#endregion 🎛️Controls
