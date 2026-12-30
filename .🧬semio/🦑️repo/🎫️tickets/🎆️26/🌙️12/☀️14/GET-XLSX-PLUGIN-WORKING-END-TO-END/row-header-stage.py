from pathlib import Path
import json
R=Path("🧰️framework")
def f(s): return next(p for p in R.rglob("*") if p.is_file() and s in str(p))
def e(p,a,b):
 s=p.read_text(); assert s.count(a)==1,(p,a,s.count(a)); p.write_text(s.replace(a,b))
p=f("🧬️schema/🟦️projection/🧬️schema/🔣️.json")
d=json.loads(p.read_text())
for t in d["types"]:
 if t["name"]=="TableProps":
  t["version"]+=1; t["typescript"]=t["typescript"].replace("granularity: string | null, };","granularity: string | null, rowHeaders?: boolean | null, };")
 if t["name"]=="TableRowProps":
  t["version"]+=1; t["typescript"]=t["typescript"].replace("cellIds: Array<string>, };","cellIds: Array<string>, header?: Label | null, };")
p.write_text(json.dumps(d,ensure_ascii=False,indent=2)+"\n")
p=f("🧩️component/🗃️table-image-extension-and-component/🦀️.rs")
attrs='    #[serde(default, skip_serializing_if = "Option::is_none")]\n    #[value(default, skip_serializing_if = "Option::is_none")]\n'
e(p,"    pub granularity: Option<crate::UiText>,\n}","    pub granularity: Option<crate::UiText>,\n    /// 🏷️ Reserves a stable leading track for row headers.\n"+attrs+"    pub row_headers: Option<bool>,\n}")
e(p,"    pub cell_ids: crate::UiFixedList<crate::UiText>,\n}","    pub cell_ids: crate::UiFixedList<crate::UiText>,\n    /// 🏷️ The authored row identity.\n"+attrs+"    pub header: Option<Label>,\n}")
e(p,"cell_ids: self.cell_ids.clone() }","cell_ids: self.cell_ids.clone(), header: self.header.clone() }")
p=f("🧩️component/🧾️fields/🦀️.rs")
e(p,"11 => keyboard_end: Option<TableCellCoordinate> });","11 => keyboard_end: Option<TableCellCoordinate>, 12 => row_headers: Option<bool> });")
e(p,"3 => cell_ids: UiFixedList<UiText> });","3 => cell_ids: UiFixedList<UiText>, 4 => header: Option<Label> });")
p=f("🏗️builder/📊️table-image-surface-and-extension-builders/🦀️.rs")
for a,b in [
("    granularity: Option<crate::UiText>,\n}","    granularity: Option<crate::UiText>,\n    row_headers: Option<bool>,\n}"),
("interaction_domain: None, granularity: None }","interaction_domain: None, granularity: None, row_headers: None }"),
("impl TableBuilder {","impl TableBuilder {\n    /// 🏷️ Reserves the row-header track.\n    pub fn row_headers(mut self) -> Self { self.row_headers = Some(true); self }\n"),
("                granularity: builder.granularity,","                granularity: builder.granularity,\n                row_headers: builder.row_headers,"),
("    cell_ids: crate::UiFixedList<crate::UiText>,\n}","    cell_ids: crate::UiFixedList<crate::UiText>,\n    header: Option<crate::Label>,\n}"),
("target: None, cell_ids: crate::UiFixedList::default() }","target: None, cell_ids: crate::UiFixedList::default(), header: None }"),
("impl TableRowBuilder {","impl TableRowBuilder {\n    /// 🏷️ Sets the authored row identity.\n    pub fn header(mut self, header: crate::Label) -> Self { self.header = Some(header); self }\n"),
("cell_ids: builder.cell_ids }))","cell_ids: builder.cell_ids, header: builder.header }))")]: e(p,a,b)
p=f("🛡️limits/📏️document-limits-and-text-estimates/🦀️.rs")
e(p,"TableRow(props) => props.cells.iter().map(|cell| cell.len()).sum(),","TableRow(props) => props.cells.iter().map(|cell| cell.len()).sum::<usize>() + label_bytes(&props.header),")
p=f("🧠️runtime/🧱️primitives/📊️census/🦀️.rs")
e(p,"                _ => self.row_verbs_step(&props.row_actions, props.target.as_ref(), 2),","                2 => { self.container = 3; progress(props.header.as_ref().map_or_else(SurfaceSemanticUsage::default, |value| self.inline_text(&value.0))) }\n                _ => self.row_verbs_step(&props.row_actions, props.target.as_ref(), 3),")
p=f("🎠️kernel/📤️return/🔤️json/🖼️ui/🦀️.rs")
s=p.read_text(); a=s.index("pub struct TableProps {"); b=s.index("pub struct LeafLayout",a); chunk=s[a:b]
chunk=chunk.replace("    pub granularity: Option<semio_ui_contract::UiText>,","    pub granularity: Option<semio_ui_contract::UiText>,\n    #[value(default, skip_serializing_if = \"Option::is_none\")]\n    pub row_headers: Option<bool>,")
chunk=chunk.replace("    pub cell_ids: semio_ui_contract::UiFixedList<semio_ui_contract::UiText>,","    pub cell_ids: semio_ui_contract::UiFixedList<semio_ui_contract::UiText>,\n    #[value(default, skip_serializing_if = \"Option::is_none\")]\n    pub header: Option<Label>,")
p.write_text(s[:a]+chunk+s[b:])
for p in R.rglob("🦀️.rs"):
 s=p.read_text(errors="ignore"); orig=s
 s=s.replace("let props = ui_contract::TableProps {","let props = ui_contract::TableProps { row_headers: None,")
 s=s.replace("Component::Table(TableProps { label:","Component::Table(TableProps { row_headers: None, label:")
 s=s.replace("target, cell_ids: Default::default() }","target, cell_ids: Default::default(), header: None }")
 s=s.replace("target: Some(target), cell_ids: Default::default() }","target: Some(target), cell_ids: Default::default(), header: None }")
 s=s.replace("target: None, cell_ids }","target: None, cell_ids, header: None }")
 if s!=orig:p.write_text(s)
p=f("🧵️retained/📦️wire/🧾️typed/🟦️.ts")
s=p.read_text(); s=s.replace('["type", "cells", "rowActions", "target", "cellIds"]','["type", "cells", "rowActions", "target", "cellIds", "header"]'); s=s.replace('type: "tableRow", cells, rowActions, target, cellIds });','type: "tableRow", cells, rowActions, target, cellIds, header: optional(v.header, text) });')
line=next(x for x in s.splitlines() if 'case "table":' in x)
new=line.replace('"granularity"]','"granularity", "rowHeaders"]').replace('granularity: optional(v.granularity, text) });','granularity: optional(v.granularity, text), rowHeaders: optional(v.rowHeaders, boolean) });')
assert new!=line and '"rowHeaders"' in new
p.write_text(s.replace(line,new))
p=f("🤖️generated/📜️ui-contract/🟦️.ts")
s=p.read_text().replace("granularity: string | null, };","granularity: string | null, rowHeaders?: boolean | null, };",1).replace("cellIds: Array<string>, };","cellIds: Array<string>, header?: Label | null, };",1); p.write_text(s)
