import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️puzzle2d-catalog-reveal.json";
import { handleSetActivePanelTabAction } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🔄️recovery-navigation-sync-and-panel-actions/🟦️.ts";

test("the existing browser panel reveal validates owner and uses its current dock location", () => {
  const schema = { type: "object", required: ["panelId", "controller", "cases"], properties: { panelId: { const: "framework.panel.catalogue" }, controller: { type: "string" }, cases: { type: "array", minItems: 4, items: { type: "object", required: ["id", "declared", "location", "expected"] } } } };
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const actions: unknown[] = [];
    const session = { app: { controllerId: fixture.controller, panelTabs: row.declared ? [{ kind: { kind: "app", id: fixture.panelId }, children: [], group: "workbench" }] : [] }, viewState: {} };
    const result = handleSetActivePanelTabAction({ session, hostApp: undefined, updateSpacePanel: () => { throw Error("not a host session"); }, dispatch: action => actions.push(action), locate: () => row.location, action: { controllerId: row.controller ?? fixture.controller, action: "setActivePanelTab", args: { tabId: fixture.panelId } }, applied: () => ({kind: "applied"}), refuse: reason => ({kind: reason}) } as never);
    expect(result.kind).toBe(row.expected);
    if (row.location && row.expected === "applied") {
      expect(actions).toEqual(row.location.anchor === null ? [{ type: "SET_MOBILE_PANEL_PATH", value: row.location.path }, { type: "SET_MOBILE_PANEL_VISIBLE", value: true }] : [{ type: "SET_PANEL_PATH", anchor: row.location.anchor, value: row.location.path }, { type: "SET_PANEL_VISIBLE", anchor: row.location.anchor, value: true }]);
    } else expect(actions).toEqual([]);
  }
});

test("the current product route is static and native replay does not reveal the panel", async () => {
  const root = "../../../../../../../";
  const assembly = await Bun.file(new URL(root + "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️app-assembly/🦀️.rs", import.meta.url)).text();
  const dispatch = await Bun.file(new URL(root + "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/🧱️board-event-limits-window-export-and-dispatch-work/🦀️.rs", import.meta.url)).text();
  const native = await Bun.file(new URL(root + "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/📨️command-dispatch/📇️directory-and-hub/🦀️.rs", import.meta.url)).text();
  const replay = native.slice(native.indexOf("pub fn handle_replay_shell_command"), native.indexOf("pub async fn replay_create_space_artifact"));
  expect(assembly).toContain(".args(vec![puzzle2d_node_kind_arg()])");
  expect(dispatch).toContain("dialog_id: PUZZLE2D_ADD_NODE_DIALOG_ID.into(), args: None");
  expect(replay).not.toContain("setActivePanelTab");
  expect(replay).toContain("action_id.starts_with(\"os.\")");
});

test("proposed paged catalog seam preserves authored overlay and rejects a withdrawn choice", () => {
  const { shipped, authored, expected, page, staleKind, placement } = fixture.projection;
  const rows = [...shipped];
  for (const row of authored) { const i = rows.findIndex(old => old.id === row.id); if (i < 0) rows.push(row); else rows[i] = row; }
  expect(rows).toEqual(expected);
  expect(rows.slice(page.offset, page.offset + page.count)).toEqual([expected[2]]);
  expect(rows.find(row => row.id === staleKind)?.presentation).toEqual(expected[2]?.presentation);
  expect(rows.filter(row => row.id !== staleKind).some(row => row.id === staleKind)).toBe(false);
  expect(placement).toEqual({ x: 12, y: -4 });
});

test("the existing catalog windows its UI after cloning the full merged rows", async () => {
  const root = "../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
  const snapshot = await Bun.file(new URL(root + "📸️snapshot/📇️kind-catalogs-and-shipped-kinds/🦀️.rs", import.meta.url)).text();
  const panel = await Bun.file(new URL(root + "📌️panels/🛍️catalogue/🦀️.rs", import.meta.url)).text();
  const rows = snapshot.slice(snapshot.indexOf("pub fn puzzle2d_node_kind_rows"), snapshot.indexOf("pub fn puzzle2d_node_kind_arg"));
  expect(rows).toContain("authored.to_vec()");
  expect(rows).toContain(".cloned()");
  expect(panel).toContain("let node_entries = puzzle2d_node_kind_rows(snapshot)");
  expect(panel).toContain("window_section_or_placeholder(windows, NODES_SECTION");
});

test("catalog body borrows the active snapshot before generic full snapshot cloning", async () => {
  const root = "../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
  const app = await Bun.file(new URL(root + "🔧️play-app-retained-commands-and-tool-proofs/🦀️.rs", import.meta.url)).text();
  const panel = await Bun.file(new URL(root + "📌️panels/🛍️catalogue/🦀️.rs", import.meta.url)).text();
  const start = app.indexOf("pub(super) fn render_body"), clone = app.indexOf("doc.snapshot.value().clone()", start), call = app.indexOf("catalogue::render_snapshot(doc.snapshot.value()", start);
  expect(call).toBeGreaterThan(start); expect(call).toBeLessThan(clone);
  expect(panel).toContain("pub fn render_snapshot(snapshot: &Value");
});

test("reference pages preserve the full overlay for shipped, owner and duplicate keys", () => {
  const key = row => typeof row.id === "string" ? JSON.stringify([typeof row.nodeKind === "string" ? row.nodeKind : null, row.id]) : null;
  for (const sample of fixture.overlayCases) {
    const full = [...sample.base], positions = new Map();
    full.forEach((row, i) => { const k = key(row); if (k !== null) positions.set(k, i); });
    for (const row of sample.authored) { const k = key(row); if (k === null) continue; if (!positions.has(k)) { positions.set(k, full.length); full.push(row); } else full[positions.get(k)] = row; }
    const indexed = [];
    for (let i=0;i<sample.base.length;i++) { const row=sample.base[i], k=key(row); const lastBase=k!==null && sample.base.findLastIndex(other=>key(other)===k)===i; const replacement=lastBase ? sample.authored.findLast(other=>key(other)===k) : undefined; indexed.push(replacement ?? row); }
    for (let i=0;i<sample.authored.length;i++) { const row=sample.authored[i], k=key(row); if(k===null || sample.base.some(other=>key(other)===k) || sample.authored.findIndex(other=>key(other)===k)!==i) continue; indexed.push(sample.authored.findLast(other=>key(other)===k)); }
    expect(indexed).toEqual(full);
    for (const size of [1,2,4]) for(let at=0;at<full.length+1;at+=size) expect(indexed.slice(at,at+size)).toEqual(full.slice(at,at+size));
    expect(indexed.some(row=>row.id==="stale-missing")).toBe(false);
  }
});

test("the intrinsic value and current overlay still need a retained projection owner", async () => {
  const root = "../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
  const authority = await Bun.file(new URL(root + "📸️snapshot/🌱️play-snapshot-authority/🦀️.rs", import.meta.url)).text();
  expect(authority).toContain("self.value.get_or_init(|| std::sync::Arc::new");
  expect(authority).toContain("ToValue::to_value(self.typed.as_ref())");
  expect(new Ajv().validate({ type: "array", minItems: 3, items: { type: "object", required: ["id", "base", "authored"], properties: { id: { type: "string" }, base: { type: "array" }, authored: { type: "array" } } } }, fixture.overlayCases)).toBe(true);
});
