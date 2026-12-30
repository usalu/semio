//! 🧾️ VDI 3805 sheet attributes: the identity of the selected variant and the mandatory attributes (Blattmerkmale) its sheet lists, in the order of the sheet and with their units, or the data of a selected sheet without products and the way to add one; the editor writes every attribute through `setField` at its value path.

use super::super::projection::{self, Cell, Focus, Raw, SheetRow};
use super::sheets::add_product_row;
use super::super::{Context, ATTRIBUTES, DOMAIN};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_vdi3805_model::{attributes_from_records, text_in, CatalogueProduct, ExtensionBag, SheetId};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{action_row, info_row, number_input_row, text_input_row, Panel};
use semio_s_plugin_norm_app_surface::{chrome, ui_value_text};
use semio_ui_locale::Locale;

fn source_field_detail(sheet: u16, family: &str, position: usize, date: u32) -> Option<(&'static str, &'static str)> {
    if sheet == 2 && family == "700" && date >= 202211 {
        return match position {
            36 => Some(("Control characteristic", "Regelcharakteristik")),
            40 => Some(("Retired medium code; do not use", "Entfallene Medienkennzahl; nicht verwenden")),
            41 => Some(("Retired manual control; do not use", "Entfallene Handverstellung; nicht verwenden")),
            42 => Some(("Maximum glycol percentage", "Maximaler Glykolanteil")),
            _ => None,
        };
    }
    if sheet == 27 && family == "710.03" && date >= 202507 {
        return match position {
            4 => Some(("Heating-network connection", "Anschluss ans Heizungsnetz")),
            5 => Some(("Parallel water paths", "Parallele Wasserwege")),
            6 => Some(("Serial water paths", "Serielle Wasserwege")),
            7 => Some(("Length in millimetres", "Länge in Millimetern")),
            _ => None,
        };
    }
    if sheet == 27 && family == "710.31" && date >= 202507 {
        return match position {
            3 => Some(("Heating or cooling", "Heizen oder Kühlen")),
            4 => Some(("Thermal output", "Wärme- oder Kühlleistung")),
            5 => Some(("Output exponent", "Leistungsexponent")),
            6 => Some(("Output constant", "Leistungskonstante")),
            7 => Some(("Mass", "Masse")),
            8 => Some(("Water content", "Wasserinhalt")),
            9 => Some(("Retired width; do not use", "Entfallene Breite; nicht verwenden")),
            10 => Some(("Thermal insulation present", "Wärmedämmung vorhanden")),
            _ => None,
        };
    }
    if sheet == 27 && family == "710.32" && date >= 202507 {
        return match position {
            3 => Some(("Headpiece type", "Kopfstückart")),
            4 => Some(("Supply connections", "Vorlaufanschlüsse")),
            5 => Some(("Return connections", "Rücklaufanschlüsse")),
            6 => Some(("Headpiece width in millimetres", "Kopfstückbreite in Millimetern")),
            _ => None,
        };
    }
    if sheet == 20 && position == 2 && date >= 201901 {
        return match family { "300" => Some(("Installation position", "Aufstellung")), "400" => Some(("Construction type", "Bauart")), _ => None };
    }
    if sheet != 18 { return None; }
    match (family, position) {
        ("710.02", 6) if date >= 201309 => Some(("Retained factor; do not use", "Beibehaltener Faktor; nicht verwenden")),
        ("710.02", 7) if date >= 201309 => Some(("Pipe record index", "Rohrdatensatzindex")),
        ("710.02", 8) if date >= 201309 => Some(("Edge zone permitted", "Randzone zulässig")),
        ("710.02", 9) if date >= 201309 => Some(("Occupied zone permitted", "Aufenthaltszone zulässig")),
        ("710.07", 14) if date >= 201309 => Some(("Retained factor; do not use", "Beibehaltener Faktor; nicht verwenden")),
        ("710.07", 15) if date >= 201309 => Some(("Minimum register width", "Minimale Registerbreite")),
        ("710.07", 16) if date >= 201309 => Some(("Minimum section width", "Minimale Sektionsbreite")),
        ("710.07", 17) if date >= 201309 => Some(("Connecting pipe index", "Verbindungsrohrindex")),
        ("710.07", 18) if date >= 201309 => Some(("Image record index", "Bilddatensatzindex")),
        ("700", 16) if date >= 201408 => Some(("Calculation method", "Berechnungsart")),
        ("700", 17) if date >= 201408 => Some(("Suitable for cooling", "Für Kühlung geeignet")),
        ("700", 18) if date >= 201408 => Some(("Insulation table extension", "Dämmungstabelle erweiterbar")),
        ("700", 19) if date >= 201408 => Some(("Covering table extension", "Überdeckungstabelle erweiterbar")),
        ("710.21", 22) if date >= 201610 => Some(("Insulation record index", "Dämmungsdatensatzindex")),
        ("710.21", 23) if date >= 201610 => Some(("Covering record index", "Überdeckungsdatensatzindex")),
        ("710.51", 5) if date >= 201309 => Some(("Quantity per square metre", "Menge je Quadratmeter")),
        ("710.51", 6) if date >= 201309 => Some(("Article record index", "Artikeldatensatzindex")),
        ("710.51", 7) if date >= 201309 => Some(("Insulation record index", "Dämmungsdatensatzindex")),
        ("710.51", 8) if date >= 201309 => Some(("Rounding value", "Rundungswert")),
        ("710.51", 9) if date >= 201309 => Some(("Packaging alternative", "Verpackungsalternative")),
        ("710.51", 10) if date >= 201309 => Some(("Include in material calculation", "Bei Materialermittlung berücksichtigen")),
        ("710.82", 4) if date >= 201408 => Some(("Floor-covering code", "Oberbodenbelagskennziffer")),
        ("710.82", 5) if date >= 201408 => Some(("Thermal conductivity", "Wärmeleitfähigkeit")),
        ("710.82", 6) if date >= 201408 => Some(("Covering thickness", "Oberbodenbelagsdicke")),
        ("710.82", 7) if date >= 201408 => Some(("Free-entry description", "Beschreibung der freien Eingabe")),
        ("710.12", 3) if date >= 201904 => Some(("Article record index", "Artikeldatensatzindex")),
        ("710.12", 4) if date >= 201904 => Some(("Connection form", "Anschlussform")),
        ("710.12", 5) if date >= 201904 => Some(("Connection type", "Verbindungsart")),
        ("710.12", 6) if date >= 201904 => Some(("Diameter designation", "Durchmesserangabe")),
        ("710.12", 7) if date >= 201904 => Some(("Connection diameter", "Verbindungsdurchmesser")),
        ("400", 2) if date >= 201904 => Some(("Operating mode", "Betriebsart")),
        ("710.52", 3) if date >= 201904 => Some(("Installation direction", "Verlegerichtung")),
        ("710.52", 4) if date >= 201904 => Some(("Pipe-spacing record index", "Verlegeabstandsdatensatzindex")),
        _ => None,
    }
}

fn identity_rows(context: &Context<'_, '_>, product: &CatalogueProduct, ns: &str) -> UiAssemblyResult<Vec<BuiltNode>> {
    let locale = context.locale;
    let title = text_in(&product.title, if locale == Locale::De { "de" } else { "en" });
    let family = projection::family_of(context.document, &product.id).map_or(0, |family| family.members.len());
    let mut rows = vec![
        info_row(&format!("{ns}.variant"), &format!("{}: {}", chrome("Variant", "Variante", locale), product.id), Some(title))?,
        info_row(&format!("{ns}.sheet"), &format!("{}: {}", chrome("Sheet", "Blatt", locale), product.sheet.0), None)?,
        info_row(&format!("{ns}.family"), &format!("{}: {}", chrome("Product family", "Produktfamilie", locale), product.identity.product_group), Some(projection::counted(locale, family, ("variant", "variants"), ("Variante", "Varianten"))))?,
        info_row(&format!("{ns}.article"), &format!("{}: {}", chrome("Article number", "Artikelnummer", locale), product.identity.article_number), Some(format!("{}: {}", chrome("Manufacturer", "Hersteller", locale), product.identity.manufacturer_code)))?,
    ];
    if let Some(geometry) = &product.configuration.geometry_ref {
        rows.push(info_row(&format!("{ns}.geometry"), &format!("{}: {geometry}", chrome("Geometry", "Geometrie", locale)), None)?);
    }
    let curves = projection::curve_ids(context.document, product);
    if !curves.is_empty() {
        rows.push(info_row(&format!("{ns}.curves"), &format!("{}: {}", chrome("Characteristic curves", "Kennlinien", locale), curves.join(", ")), None)?);
    }
    Ok(rows)
}

fn edit_row(context: &Context<'_, '_>, row: &str, cell: &Cell, ns: &str) -> UiAssemblyResult<BuiltNode> {
    let path = projection::attribute_path(row, &cell.key);
    let label = cell.stored_label(context.locale);
    let id = format!("{ns}.{}", cell.key.replace(['[', ']', '.'], "-"));
    match &cell.raw {
        Raw::Number(value) => number_input_row(context.surface.controller(), &id, &label, *value, &path),
        Raw::Text(text) => text_input_row(context.surface.controller(), &id, &label, text, &path),
    }
}

/// 🎚️ One section per attribute with a list of choices: a row writes its stored code, and the current choice is marked by glyph and word.
fn choice_panels<'a, 'w>(context: &Context<'a, 'w>, mut panel: Panel<'a, 'w>, ns: &str, row: &str, cells: &[Cell]) -> UiAssemblyResult<Panel<'a, 'w>> {
    let locale = context.locale;
    for cell in cells {
        let Raw::Text(current) = &cell.raw else { continue };
        let choices = cell.choices();
        if choices.is_empty() {
            continue;
        }
        let id = format!("{ns}.{}", cell.key.replace(['[', ']', '.'], "-"));
        let title = format!("{}: {}", chrome("Choose", "Auswählen", locale), cell.name(locale));
        panel = panel.windowed(&id, &title, true, &choices, "–", |(code, name)| {
            let (glyph, state) = if code == current { ("●", chrome("selected", "gewählt", locale)) } else { ("○", chrome("not selected", "nicht gewählt", locale)) };
            action_row(context.surface.controller(), &format!("{id}.{code}"), &format!("{glyph} {}", name.resolve(&locale)), Some(state), "setField", vec![("path", ui_value_text(projection::attribute_path(row, &cell.key))?), ("value", ui_value_text(*code)?)])
        })?;
    }
    Ok(panel)
}

/// 🔀️ While the attributes are of another kind than the sheet describes: the action that reads them again from the native records.
fn kind_panel<'a, 'w>(context: &Context<'a, 'w>, panel: Panel<'a, 'w>, ns: &str, row: &str, product: &CatalogueProduct) -> UiAssemblyResult<Panel<'a, 'w>> {
    let described = attributes_from_records(product.sheet, &product.records).kind();
    if !context.surface.editable() || described == product.configuration.attributes.kind() {
        return Ok(panel);
    }
    let locale = context.locale;
    let label = chrome("Read attributes from the native records", "Attribute aus den nativen Datensätzen lesen", locale);
    let note = chrome("The attributes belong to another sheet. This replaces them; undo brings them back.", "Die Attribute gehören zu einem anderen Blatt. Sie werden ersetzt; Rückgängig holt sie zurück.", locale);
    let read = action_row(context.surface.controller(), &format!("{ns}.kind.read"), &label, Some(note), "setField", vec![("path", ui_value_text(projection::attribute_path(row, "kind"))?), ("value", ui_value_text(described)?)])?;
    panel.fixed(&format!("{ns}.kind"), &chrome("Attribute kind", "Attributart", locale), true, vec![read])
}

/// 🧩️ Every owner of extension fields in reading order: the catalogue, its file header, then the selected product and its native records, each with its label and its value path.
fn extension_owners<'a>(context: &'a Context<'_, '_>, product: Option<&'a CatalogueProduct>) -> Vec<(String, String, &'a ExtensionBag)> {
    let catalog = &context.document.catalog;
    let locale = context.locale;
    let mut owners = vec![(chrome("Catalogue", "Katalog", locale), "catalog".to_string(), &catalog.extensions), (chrome("File header", "Dateikopf", locale), "catalog.file".to_string(), &catalog.file.extensions)];
    if let Some(product) = product {
        let row = catalog.product_path(product);
        owners.push((format!("{} {}", chrome("Product", "Produkt", locale), product.id), row.clone(), &product.extensions));
        owners.extend(product.records.iter().enumerate().map(|(index, record)| (format!("{} {} · {}", chrome("Record", "Satz", locale), index + 1, record.family.0), format!("{row}.records[{index}]"), &record.extensions)));
    }
    owners
}

/// 🧩️ The extension fields of every owner: each field with its value and its removal, and per owner the entry that adds a field by name.
fn extension_panel<'a, 'w>(context: &Context<'a, 'w>, panel: Panel<'a, 'w>, ns: &str, product: Option<&CatalogueProduct>) -> UiAssemblyResult<Panel<'a, 'w>> {
    let locale = context.locale;
    let owners = extension_owners(context, product);
    let fields: Vec<_> = owners.iter().enumerate().flat_map(|(owner, (label, path, bag))| bag.fields.iter().enumerate().map(move |(at, (name, value))| (owner, at, label, path, name, value))).collect();
    let empty = chrome("No extension fields.", "Keine Erweiterungsfelder.", locale);
    let panel = panel.windowed(&format!("{ns}.extensions"), &chrome("Extension fields", "Erweiterungsfelder", locale), true, &fields, &empty, |(owner, at, label, path, name, value)| {
        let id = format!("{ns}.extensions.{owner}.{at}");
        let label = format!("{label} · {name}");
        if context.surface.editable() {
            text_input_row(context.surface.controller(), &id, &label, value, &format!("{path}.extensions.fields.{name}"))
        } else {
            info_row(&id, &label, Some((*value).to_owned()))
        }
    })?;
    if !context.surface.editable() {
        return Ok(panel);
    }
    let panel = panel.windowed(&format!("{ns}.remove-extension"), &chrome("Remove extension field", "Erweiterungsfeld entfernen", locale), true, &fields, &empty, |(owner, at, label, path, name, _)| {
        action_row(context.surface.controller(), &format!("{ns}.remove-extension.{owner}.{at}"), &format!("{label} · {name}"), None, "setField", vec![("path", ui_value_text(format!("{path}.extensions.fields.{name}"))?), ("value", UiValue::Null)])
    })?;
    let named: Vec<_> = owners.iter().enumerate().collect();
    panel.windowed(&format!("{ns}.new-extension"), &chrome("Add extension field by name", "Erweiterungsfeld nach Namen hinzufügen", locale), true, &named, &empty, |(owner, (label, path, _))| {
        text_input_row(context.surface.controller(), &format!("{ns}.new-extension.{owner}"), label, "", &format!("{path}.extensions.fields"))
    })
}

fn sheet_data_rows(sheet: &SheetRow, ns: &str, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let missing = || "–".to_owned();
    let mut rows = vec![
        info_row(&format!("{ns}.title"), &sheet.title, None)?,
        info_row(&format!("{ns}.status"), &format!("{}: {}", chrome("Status", "Status", locale), sheet.status), None)?,
        info_row(&format!("{ns}.domains"), &format!("{}: {}", chrome("Domain", "Gewerk", locale), if sheet.domains.is_empty() { missing() } else { sheet.domains.clone() }), None)?,
        info_row(&format!("{ns}.edition"), &format!("{}: {}", chrome("Current edition", "Aktuelle Ausgabe", locale), sheet.edition.clone().unwrap_or_else(missing)), None)?,
    ];
    if let Some(draft) = &sheet.related_draft {
        rows.push(info_row(&format!("{ns}.draft"), &format!("{}: {draft}", chrome("Related draft", "Zugehöriger Entwurf", locale)), None)?);
    }
    Ok(rows)
}

/// 📭️ The window while no product is in focus: the data of the selected sheet, the attributes its products state and the way to add the first one.
fn render_without_product(context: &Context<'_, '_>, ns: &str, focus: &Focus) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let sheets = projection::sheet_rows(context.document, locale);
    let sheet = sheets.iter().find(|row| focus.sheet == Some(row.id));
    let mut panel = Panel::new(ns, context.windows, context.surface.controller(), DOMAIN)?;
    if let Some(sheet) = sheet {
        panel = panel.fixed(&format!("{ns}.sheet"), &chrome("Selected sheet", "Gewähltes Blatt", locale), true, sheet_data_rows(sheet, &format!("{ns}.sheet"), locale)?)?;
    }
    let reason = sheet.filter(|row| !row.admits_products).map(|row| match row.id {
        1 => chrome("Part 1 describes the data structure; products belong to the sheets that follow it.", "Teil 1 beschreibt die Datenstruktur; Produkte gehören zu den folgenden Blättern.", locale),
        _ => chrome("The sheet is reserved and not published, so no product can belong to it.", "Das Blatt ist reserviert und nicht veröffentlicht, daher kann kein Produkt dazu gehören.", locale),
    });
    let mut rows = vec![info_row(&format!("{ns}.empty.hint"), &projection::no_product_text(focus, locale), reason.clone())?];
    if context.surface.editable() && reason.is_none() {
        rows.push(add_product_row(context, &format!("{ns}.empty.add-product"), sheet)?);
    }
    panel = panel.fixed(&format!("{ns}.empty"), &chrome("Products", "Produkte", locale), true, rows)?;
    let cells = sheet.map(|row| projection::attribute_cells(&attributes_from_records(SheetId(row.id), &[]))).unwrap_or_default();
    if !cells.is_empty() {
        panel = panel.windowed(&format!("{ns}.expected"), &chrome("Attributes a product of this sheet states", "Merkmale, die ein Produkt dieses Blattes angibt", locale), true, &cells, "–", |cell| info_row(&format!("{ns}.expected.{}", cell.key), &cell.shown_label(locale), None))?;
    }
    extension_panel(context, panel, ns, None)?.build()
}

/// 🧾️ The body of the sheet attributes.
pub fn render(context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    let ns = context.surface.body_key(ATTRIBUTES);
    let locale = context.locale;
    let focus = projection::focus(context.document, context.picked);
    let Some(product) = focus.product.as_deref().and_then(|id| projection::product(context.document, id)) else {
        return render_without_product(context, &ns, &focus);
    };
    let cells = projection::product_cells(product);
    let row = context.document.catalog.product_path(product);
    let mut panel = Panel::new(&ns, context.windows, context.surface.controller(), DOMAIN)?.fixed(&format!("{ns}.identity"), &chrome("Identity", "Kennung", locale), true, identity_rows(context, product, &format!("{ns}.identity"))?)?;
    panel = kind_panel(context, panel, &ns, &row, product)?;
    panel = panel.windowed(&format!("{ns}.list"), &chrome("Attributes of the sheet", "Merkmale des Blattes", locale), true, &cells, &chrome("This sheet lists no attributes.", "Dieses Blatt nennt keine Merkmale.", locale), |cell| info_row(&format!("{ns}.attribute.{}", cell.key.replace(['[', ']', '.'], "-")), &cell.shown_label(locale), Some(cell.shown(locale))))?;
    if context.surface.editable() {
        let entered: Vec<&Cell> = cells.iter().filter(|cell| cell.choices().is_empty()).collect();
        panel = panel.windowed(&format!("{ns}.edit"), &chrome("Edit attributes", "Merkmale bearbeiten", locale), true, &entered, &chrome("This sheet lists no attributes.", "Dieses Blatt nennt keine Merkmale.", locale), |cell| edit_row(context, &row, cell, &format!("{ns}.edit")))?;
        panel = choice_panels(context, panel, &format!("{ns}.choose"), &row, &cells)?;
    }
    let source_fields: Vec<_> = product.records.iter().enumerate().flat_map(|(record_index, record)| {
        let fields = record.fields.iter().enumerate().skip(1).map(move |(field_index, value)| (record_index, field_index, record.family.0.as_str(), value.as_str()));
        let append = (context.surface.editable() && !record.fields.is_empty()).then_some((record_index, record.fields.len(), record.family.0.as_str(), ""));
        fields.chain(append)
    }).collect();
    panel = panel.windowed(&format!("{ns}.records"), &chrome("Source record fields", "Quelldatensatzfelder", locale), true, &source_fields, &chrome("No source record fields.", "Keine Quelldatensatzfelder.", locale), |(record_index, field_index, family, value)| {
        let id = format!("{ns}.records.{record_index}.{field_index}");
        let mut label = format!("{family} · {} {}", chrome("field", "Feld", locale), field_index + 1);
        if let Some((en, de)) = source_field_detail(product.sheet.0, family, field_index + 1, context.document.correction_as_of.key()) { label.push_str(&format!(" · {}", chrome(en, de, locale))); }
        if context.surface.editable() {
            let path = format!("{row}.records[{record_index}].fields[{field_index}]");
            text_input_row(context.surface.controller(), &id, &label, value, &path)
        } else {
            info_row(&id, &label, Some((*value).to_owned()))
        }
    })?;
    if context.surface.editable() {
        let appendable: Vec<_> = product.records.iter().enumerate().filter(|(_, record)| !record.fields.is_empty()).collect();
        panel = panel.windowed(&format!("{ns}.empty-fields"), &chrome("Append empty source field", "Leeres Quellfeld anhängen", locale), true, &appendable, &chrome("No source records.", "Keine Quelldatensätze.", locale), |(index, record)| {
            let path = format!("{row}.records[{index}].fields[{}]", record.fields.len());
            let label = format!("{} · {} {}", record.family.0, chrome("record", "Datensatz", locale), index + 1);
            action_row(context.surface.controller(), &format!("{ns}.empty-fields.{index}"), &label, None, "setField", vec![("path", ui_value_text(path)?), ("value", ui_value_text("")?)])
        })?;
        let path = format!("{row}.records[{}].fields[0]", product.records.len());
        let family = text_input_row(context.surface.controller(), &format!("{ns}.new-record.family"), &chrome("Add source record by family", "Quelldatensatz nach Satzart hinzufügen", locale), "", &path)?;
        let count = info_row(&format!("{ns}.new-record.count"), &format!("{}: {}", chrome("Source records", "Quelldatensätze", locale), product.records.len()), None)?;
        panel = panel.fixed(&format!("{ns}.new-record"), &chrome("Add source record", "Quelldatensatz hinzufügen", locale), true, vec![count, family])?;
    }
    extension_panel(context, panel, &ns, Some(product))?.build()
}

#[cfg(test)]
mod tests {
    use super::source_field_detail;

    #[test]
    fn published_source_labels_follow_sheet_and_date() {
        for line in include_str!("../../../🧪️tests/🧫️fixtures/part18-source-labels.tsv").lines().skip(1) {
            let fields: Vec<_> = line.split('\t').collect();
            let actual = source_field_detail(fields[0].parse().unwrap(), fields[1], fields[2].parse().unwrap(), fields[3].parse().unwrap());
            let expected = if fields[4] == "-" { None } else { Some((fields[4], fields[5])) };
            assert_eq!(actual, expected);
        }
    }
}
