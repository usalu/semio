from pathlib import Path
import json
import os
changes = {}
def get(path):
 p=Path(path); return changes.get(p,p.read_text())
def put(path,text): changes[Path(path)]=text
def replace(path,old,new):
 s=get(path)
 if s.count(old)!=1: raise RuntimeError(f"{path}: expected exactly one: {old[:80]!r}, found {s.count(old)}")
 put(path,s.replace(old,new))
ui="🧰️framework/🔨️modules/🖱️ui/🧬️contract/"
basic=ui+"🧩️component/🎨️basic-widget-props/🦀️.rs"
marker="pub struct ContainerProps {"
declaration='''/// 📷️ A proposed destination for one current-view capture; it grants no action authority.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(crate = "::semio_framework_value", rename_all = "camelCase")]
#[derive(semio_framework_value::NativeReceive,semio_framework_value::RetireOwned)]
pub struct CaptureDestination {
    pub subject_domain: crate::UiText,
    pub asset_domain: crate::UiText,
    pub subject_id: crate::UiText,
    pub asset_id: crate::UiText,
    pub asset_selection_id: crate::UiText,
}

'''
s=get(basic);i=s.index("#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]",s.index("Props for `Component::Container`"));put(basic,s[:i]+declaration+s[i:])
replace(basic, '    pub drop_overlay: Option<DropOverlaySpec>,\n}', '    pub drop_overlay: Option<DropOverlaySpec>,\n    #[serde(default, skip_serializing_if = "crate::UiFixedList::is_empty")]\n    #[value(default, skip_serializing_if = "crate::UiFixedList::is_empty")]\n    pub capture_destinations: crate::UiFixedList<CaptureDestination, 1>,\n}')
module=ui+"🧩️component/🦀️.rs";replace(module,"packed_text_leaf, progress_fraction, ButtonProps, ContainerProps,", "packed_text_leaf, progress_fraction, ButtonProps, CaptureDestination, ContainerProps,")
fields=ui+"🧩️component/🧾️fields/🦀️.rs";replace(fields, '        $visitor!(ContainerProps { 0 => role: ContainerRole, 1 => label: Option<Label>, 2 => description: Option<UiText>, 3 => required: Option<bool>, 4 => error: Option<UiText>, 5 => default_open: Option<bool>, 6 => drop_overlay: Option<DropOverlaySpec> });', '        $visitor!(CaptureDestination { 0 => subject_domain: UiText, 1 => asset_domain: UiText, 2 => subject_id: UiText, 3 => asset_id: UiText, 4 => asset_selection_id: UiText });\n        $visitor!(ContainerProps { 0 => role: ContainerRole, 1 => label: Option<Label>, 2 => description: Option<UiText>, 3 => required: Option<bool>, 4 => error: Option<UiText>, 5 => default_open: Option<bool>, 6 => drop_overlay: Option<DropOverlaySpec>, 7 => capture_destinations: UiFixedList<CaptureDestination, 1> });')
roots=[Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/📃️paged-text/🦀️.rs"),Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🛡️limits/🧪️tests/🔬️unit/🦀️.rs"),Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🏗️builder/📚️stack-container-text-and-button-builders/🦀️.rs"),Path("🧰️framework/🔨️modules/🖱️ui/🧠️runtime/🧪️tests/🔬️cursor-unit/🦀️.rs"),Path("🧰️framework/🔨️modules/🖱️ui/🧠️runtime/⏭️cursor/🧰️testkit/🦀️.rs")]
import re
for p in roots:
 s=get(p);s,n=re.subn(r"(ContainerProps \{ role: [^}]*?drop_overlay: None)( \})",r"\1, capture_destinations: Default::default()\2",s);assert n==1,(p,n);put(p,s)
import os
base = Path("🧰️framework/🛍️products/💻️os/🔨️modules")
for root, dirs, files in os.walk(base):
 dirs[:] = [d for d in dirs if not d.startswith(".") and d not in ("target", "node_modules", "build", "dist")]
 for file in files:
  if not file.endswith(".rs"): continue
  p = Path(root) / file
  try: source = get(p)
  except (UnicodeError, OSError): continue
  pattern = r"ContainerProps\s*\{[^{}\n]*?drop_overlay\s*:\s*None\s*\}"
  def add_destination(match):
   return re.sub(r"(drop_overlay\s*:\s*None)(\s*\})$",r"\1, capture_destinations: Default::default()\2",match.group())
  changed, n = re.subn(pattern,add_destination,source)
  if n: put(p,changed)
builder=ui+"🏗️builder/📚️stack-container-text-and-button-builders/🦀️.rs";replace(builder, '                drop_overlay: builder.drop_overlay,\n', '                drop_overlay: builder.drop_overlay,\n                capture_destinations: Default::default(),\n')
test=ui+"🛡️limits/🧪️tests/🧩️components/🦀️.rs";replace(test, '        drop_overlay: Some(DropOverlaySpec { title: label("Drop"), hint: label("here"), accept: Some(ui_text("image/*")) }),\n', '        drop_overlay: Some(DropOverlaySpec { title: label("Drop"), hint: label("here"), accept: Some(ui_text("image/*")) }),\n        capture_destinations: Default::default(),\n')
limits=ui+"🛡️limits/📏️document-limits-and-text-estimates/🦀️.rs";replace(limits,"Container(props) => label_bytes(&props.label) + props.description.as_deref().map_or(0, str::len) + props.error.as_deref().map_or(0, str::len),", "Container(props) => label_bytes(&props.label) + props.description.as_deref().map_or(0, str::len) + props.error.as_deref().map_or(0, str::len) + props.capture_destinations.iter().map(|target| target.subject_domain.len() + target.asset_domain.len() + target.subject_id.len() + target.asset_id.len() + target.asset_selection_id.len()).sum::<usize>(),")
schema=ui+"🧬️schema/🟦️projection/🧬️schema/🔣️.json";s=get(schema);d=json.loads(s);c=next(t for t in d["types"] if t["name"]=="ContainerProps");old=c["typescript"];new=old.replace("dropOverlay: DropOverlaySpec | null,", "dropOverlay: DropOverlaySpec | null, captureDestinations?: CaptureDestination[],");assert old!=new
old_escaped=json.dumps(old,ensure_ascii=False);new_escaped=json.dumps(new,ensure_ascii=False);assert s.count(old_escaped)==1;s=s.replace(old_escaped,new_escaped)
entry={'name': 'CaptureDestination', 'version': 1, 'typescript': '/** 📷️ A proposed capture destination, never write authority. */\nexport type CaptureDestination = { subjectDomain: string, assetDomain: string, subjectId: string, assetId: string, assetSelectionId: string };'};needle='    {"name": "ContainerProps"';assert s.count(needle)==1;s=s.replace(needle,'    '+json.dumps(entry,ensure_ascii=False,separators=(',', ': '))+',\n'+needle);put(schema,s)
generated="🧰️framework/🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts";replace(generated,old,entry["typescript"]+"\n\n"+new)
decoder=ui+"🧵️retained/📦️wire/🧾️typed/🟦️.ts";replace(decoder,"Component, DropOverlaySpec,", "Component, CaptureDestination, DropOverlaySpec,")
replace(decoder, '  *selectItem(value: unknown): Program<SelectItem>', '  *captureDestination(value: unknown): Program<CaptureDestination> { const v = yield* this.record(value, ["subjectDomain", "assetDomain", "subjectId", "assetId", "assetSelectionId"]); yield 128; return this.fixed({ subjectDomain: text(v.subjectDomain), assetDomain: text(v.assetDomain), subjectId: text(v.subjectId), assetId: text(v.assetId), assetSelectionId: text(v.assetSelectionId) }); }\n  *selectItem(value: unknown): Program<SelectItem>')
replace(decoder, 'const v = yield* this.record(value, ["type", "role", "label", "description", "required", "error", "defaultOpen", "dropOverlay"]);', 'const v = yield* this.record(value, ["type", "role", "label", "description", "required", "error", "defaultOpen", "dropOverlay", "captureDestinations"]);\n        const captureDestinations = yield* this.list(v.captureDestinations === undefined ? [] : v.captureDestinations, item => this.captureDestination(item), 1);')
replace(decoder,'defaultOpen: optional(v.defaultOpen, boolean), dropOverlay });','defaultOpen: optional(v.defaultOpen, boolean), dropOverlay, ...(captureDestinations.length ? { captureDestinations } : {}) });')
source="✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️sourcing-app/🦀️.rs"
old='    details_fields::stack("sourcing-photo-editor", vec![field, camera_controls::render(&row.id, photo, locale)?, remove]).map(Some)'
new='''    let mut node = details_fields::stack("sourcing-photo-editor", vec![field, camera_controls::render(&row.id, photo, locale)?, remove])?;
    let ui::Component::Container(props) = &mut node.component else { return Err(refused(())); };
    let text = |value: &str| UiText::try_from_str(value).ok_or_else(|| refused(()));
    props.capture_destinations.try_push(ui::CaptureDestination {
        subject_domain: text(SOURCING_ROWS_DOMAIN)?,
        asset_domain: text(SOURCING_IMAGES_DOMAIN)?,
        subject_id: text(&row.id)?,
        asset_id: text(&photo.id)?,
        asset_selection_id: text(selected_image)?,
    }).map_err(refused)?;
    Ok(Some(node))'''
replace(source,old,new)
react="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/"
node=react+"🧱️node-tree/🟦️.tsx";s=get(node);s='import { observeCaptureDestinationV1 } from "../📷️capture-destination/🟦️.ts";\n'+s;put(node,s)
replace(node, 'function ContainerView({ store, record, context }: RecordViewProps) {\n', 'function ContainerView({ store, record, context }: RecordViewProps) {\n  useEffect(() => observeCaptureDestinationV1(store, record, context.localDocumentOwner), [store, record, context.localDocumentOwner]);\n')
put(react+"📷️capture-destination/🟦️.ts", '/** 📷️ Observes mounted declarations under their real document and retained-node owners. */\nimport type { CaptureDestination, UiNodeRecord } from "@semio-tech/framework-manifest/ui-contract-and-canvas-types";\nimport type { UiDocumentStore } from "../📃️UiDocumentStore/🟦️.tsx";\nimport type { LocalDocumentOwnerV1 } from "../🧭️local-document-owner/🟦️.ts";\n\ntype Entry = Readonly<{ record: UiNodeRecord; target: CaptureDestination }>;\nconst owners = new WeakMap<LocalDocumentOwnerV1, WeakMap<UiDocumentStore, Set<Entry>>>();\nconst text = (value: unknown): value is string => typeof value === "string" && value.trim().length > 0 && new TextEncoder().encode(value).length <= 512;\n\n/** 🪪️ Publishes a candidate only while its exact mounted record and document owner survive. */\nexport function observeCaptureDestinationV1(store: UiDocumentStore, record: UiNodeRecord, owner?: LocalDocumentOwnerV1 | null): () => void {\n  const target = record.component.type === "container" && record.component.captureDestinations?.length === 1 ? record.component.captureDestinations[0] : undefined;\n  if (!owner?.active || store.getNodeSnapshot(record.id) !== record || !target || !text(target.subjectDomain) || !text(target.assetDomain) || target.subjectDomain === target.assetDomain || !text(target.subjectId) || !text(target.assetId) || !text(target.assetSelectionId)) return () => {};\n  const byStore = owners.get(owner) ?? new WeakMap<UiDocumentStore, Set<Entry>>(); owners.set(owner, byStore);\n  const entries = byStore.get(store) ?? new Set<Entry>(); byStore.set(store, entries);\n  const entry: Entry = Object.freeze({ record, target: Object.freeze({ ...target }) }); entries.add(entry);\n  return () => { entries.delete(entry); if (!entries.size) byStore.delete(store); };\n}\n\n/** 🔎️ Reads one unambiguous live candidate; this is not capture authority. */\nexport function readCaptureDestinationV1(owner: LocalDocumentOwnerV1, store: UiDocumentStore): Entry | null {\n  if (!owner.active) return null;\n  let found: Entry | null = null;\n  for (const entry of owners.get(owner)?.get(store) ?? []) {\n    if (store.getNodeSnapshot(entry.record.id) !== entry.record) continue;\n    if (found) return null;\n    found = entry;\n  }\n  return found;\n}\n')
put(react+"📷️capture-destination/cases.json", '{\n  "a": {\n    "subjectDomain": "rows",\n    "assetDomain": "images",\n    "subjectId": "object-a",\n    "assetId": "photo-a",\n    "assetSelectionId": "opaque-a"\n  },\n  "b": {\n    "subjectDomain": "rows",\n    "assetDomain": "images",\n    "subjectId": "object-b",\n    "assetId": "photo-b",\n    "assetSelectionId": "opaque-b"\n  }\n}\n')
put(react+"📷️capture-destination/🟦️.test.tsx", '// @vitest-environment jsdom\nimport { afterEach, describe, expect, it } from "vitest";\nimport { act, cleanup, render } from "@testing-library/react/pure";\nimport { UiDocumentStore } from "../📃️UiDocumentStore/🟦️.tsx";\nimport { UiNodeView } from "../🧱️node-tree/🟦️.tsx";\nimport { readCaptureDestinationV1 } from "./🟦️.ts";\nimport cases from "./cases.json";\n\nafterEach(cleanup);\nconst style = { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" } as const;\nconst accessibility = { label: null, description: null, live: "off", shortcut: null, hidden: false } as const;\nconst node = (target: typeof cases.a) => ({ id: 1, key: "details", component: { type: "container" as const, role: "plain" as const, label: null, description: null, required: null, error: null, defaultOpen: null, dropOverlay: null, captureDestinations: [target] }, layout: { kind: "leaf" as const, width: "hug" as const, height: "hug" as const }, style, activity: "idle" as const, disabled: false, transition: null, accessibility, bindings: [], menu: null, children: [] });\n\ndescribe("mounted capture destination observation", () => {\n  it("tracks the exact mounted owner and retained record through replacement and retirement", () => {\n    const store = new UiDocumentStore("capture"); const first = node(cases.a);\n    store.loadSnapshot({ surface: "capture", revision: 1, root: 1, nodes: [first] });\n    const owner = { id: "one", identity: {} as never, active: true, subscribeRetirement: () => () => {} };\n    const other = { ...owner, id: "other" };\n    const view = render(<UiNodeView store={store} id={1} context={{ store, localDocumentOwner: owner, onAction: () => {}, onIntent: () => {} }} />);\n    expect(readCaptureDestinationV1(owner, store)?.target).toEqual(cases.a);\n    expect(readCaptureDestinationV1(other, store)).toBeNull();\n    act(() => { store.applyPatch({ surface: "capture", baseRevision: 1, revision: 2, ops: [{ type: "setComponent", id: 1, component: node(cases.b).component }] }); });\n    expect(readCaptureDestinationV1(owner, store)?.target).toEqual(cases.b);\n    owner.active = false;\n    expect(readCaptureDestinationV1(owner, store)).toBeNull();\n    owner.active = true; view.unmount();\n    expect(readCaptureDestinationV1(owner, store)).toBeNull();\n  });\n});\n')
if os.getenv("CAPTURE_BATCH_APPLY") == "1":
 for p,s in changes.items():
  p.parent.mkdir(parents=True,exist_ok=True)
  p.write_text(s)
print(f"Wrote {len(changes)} files")
