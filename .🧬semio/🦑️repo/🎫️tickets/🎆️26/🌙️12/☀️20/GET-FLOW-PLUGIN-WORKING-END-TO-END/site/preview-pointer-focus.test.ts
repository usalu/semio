import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import { readFileSync } from "node:fs";
import fixture from "../../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🌳️outline/🔣️.json" with { type: "json" };

test("clicking a preview row gives its listbox keyboard focus", () => {
  const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🌳️outline/🟦️.tsx";
  const source = readFileSync(path, "utf8"), rows = source.slice(source.indexOf("{outline.rows.map((row, index)"));
  const match = rows.match(/onClick=\{\(\) => \{([\s\S]*?)\}\}/);
  expect(match).not.toBeNull();
  const helper = source.slice(source.indexOf("export function canvasOutlineSelectArgsV1"), source.indexOf("/** 📄️ The authored command")).replace("export function", "function");
  const compiled = new Bun.Transpiler({ loader: "ts" }).transformSync(helper + "\n" + match![1]);
  const dom = new JSDOM("<button id=pager>Later</button><ul role=listbox tabindex=0><li role=option>Rectangle</li></ul>");
  const document = dom.window.document, pager = document.querySelector("button")!, listbox = document.querySelector("ul")!, option = document.querySelector("li")!;
  const row = fixture.rows[0]!, outline = { domainId: "graph", granularity: "node" }, calls: unknown[] = []; let held = "";
  const run = new Function("list", "setHeld", "onAction", "outline", "row", compiled);
  option.addEventListener("click", () => run({ current: listbox }, (id: string) => { held = id; }, (action: string, args: unknown) => calls.push({ action, args }), outline, row));
  pager.focus(); option.click();
  const db = new Database();
  try {
    const expected = db.query("select ? as held, ? as focused, json_object(?, ?, ?, json_array(json_object(?, ?, ?, ?)), ?, ?, ?, ?) as args").get(row.id, "listbox", "domainId", "graph", "targets", "granularity", "node", "id", row.id, "merge", "replace", "method", "pick") as { held: string; focused: string; args: string };
    expect({ held, focused: document.activeElement?.getAttribute("role") }).toEqual({ held: expected.held, focused: expected.focused });
    const call = calls[0] as { action: string; args: { targets: string } };
    expect(call.action).toBe("interactionSelect");
    expect({ ...call.args, targets: JSON.parse(call.args.targets) }).toEqual(JSON.parse(expected.args));
    expect(calls).toHaveLength(1);
    const steps = source.slice(source.indexOf("export function canvasOutlineActiveV1"), source.indexOf("/** 📨️ The framework selection action")).replaceAll("export function", "function");
    const step = new Function("editorMenuKey", new Bun.Transpiler({ loader: "ts" }).transformSync(steps + "\nreturn canvasOutlineStepV1;"))(() => false);
    const moved = step({ ...outline, rows: fixture.rows }, held, "ArrowDown", false);
    const picked = step({ ...outline, rows: fixture.rows }, moved.activeId, " ", false);
    const expectedNext = db.query("select ? as id, ? as merge").get(fixture.rows[1]!.id, "invertive");
    expect(picked.select).toEqual(expectedNext);
  } finally { db.close(); dom.window.close(); }
});
