exec(open("apply.py", encoding="utf-8").read())
ED = X + "🦀️.rs"
edit(ED, "    let panels = xlsx_grid_panels(panels.into_iter().flatten().collect())?;", "    let panels = xlsx_grid_panels(panels.into_iter().flatten().collect(), view.locale, print_session.is_none())?;")
edit(ED, '''/// 🗄️ The open panels as one region above the grid that scrolls on its own, so that on a small screen they give way to the grid
/// instead of pushing it out of the window; `None` without an open panel.
fn xlsx_grid_panels(panels: Vec<semio_plugin::BuiltNode>) -> semio_plugin::UiAssemblyResult<Option<semio_plugin::BuiltNode>> {''', '''/// 🗄️ The open panels as one region above the grid that scrolls on its own, so that on a small screen they give way to the grid
/// instead of pushing it out of the window; `None` without an open panel. A `compact` region is a form, which the host keeps to a
/// quarter of the window; a page preview is not one.
fn xlsx_grid_panels(panels: Vec<semio_plugin::BuiltNode>, locale: Locale, compact: bool) -> semio_plugin::UiAssemblyResult<Option<semio_plugin::BuiltNode>> {''')
edit(ED, '''    let mut column = ui::column().try_id("xlsx-grid-panels").map_err(|_| overflow())?;
    for panel in panels {
        column = column.try_child(panel).map_err(|_| overflow())?;
    }
    let mut region = column.try_build().map_err(|_| overflow())?;''', '''    let mut region = if compact {
        let name = match locale { Locale::En => "Tool panel", Locale::De => "Werkzeugbereich" };
        let mut form = ui::form(ui::Label(semio_plugin::UiText::clipped(name))).try_id("xlsx-grid-panels").map_err(|_| overflow())?;
        for panel in panels {
            form = form.try_child(panel).map_err(|_| overflow())?;
        }
        form.try_build().map_err(|_| overflow())?
    } else {
        let mut column = ui::column().try_id("xlsx-grid-panels").map_err(|_| overflow())?;
        for panel in panels {
            column = column.try_child(panel).map_err(|_| overflow())?;
        }
        column.try_build().map_err(|_| overflow())?
    };''')
V = X + "🖼️drawings/view.rs"
edit(V, '    stack(ui::column(), "xlsx-drawing-panel", rows).map(Some)\n', '''    let region = ui::column().try_on_with(ui::Trigger::Abort, bar.action(CLOSE)?, bar.arguments("")?).map_err(overflow)?;
    stack(region, "xlsx-drawing-panel", rows).map(Some)
''')
edit(V, '''    rows.push(stack(ui::row().wrap(true), "xlsx-drawing-fields", fields)?);
''', '''    rows.push(stack(ui::row().wrap(true), "xlsx-drawing-fields", fields)?);
    if held.is_none() && session.range.is_empty() {
        let hint = bar.word("No chart yet: select cells with numbers or enter a data range such as A1:C5, then press Insert chart.", "Noch kein Diagramm: Zellen mit Zahlen markieren oder einen Datenbereich wie A1:C5 eingeben, dann Diagramm einfügen.");
        rows.push(ui::text(label(hint)).try_id("xlsx-drawing-hint").map_err(overflow)?.try_build().map_err(overflow)?);
    }
''')
O = X + "🖼️drawings/object-fields.rs"
edit(O, '        stack(ui::column(), "xlsx-sparkline-panel", rows)\n', '''        let region = ui::column().try_on_with(ui::Trigger::Abort, self.action(CLOSE)?, self.arguments("")?).map_err(overflow)?;
        stack(region, "xlsx-sparkline-panel", rows)
''')
