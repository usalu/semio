import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { deriveUtilityNodes } from "../../../../../../../🧰️framework/🔨️modules/🎯️action-bus/🟦️.ts";
import { buildUtilityRibbonSegments } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎛️UtilityTree/🟦️.tsx";
import { JSDOM } from "jsdom";
import { activeOptionLabel } from "./keyboard-select.ts";

test("Shooting transform actions are behind the initially folded utility group", () => {
  const manifest = readFileSync(resolve("✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs"), "utf8");
  const ids = ["move", "rotate", "scale"];
  for (const id of ids) expect(manifest).toContain(`group: Some("transform".into()), ..UtilityDefinition::new("${id}"`);
  const nodes = deriveUtilityNodes("shooting", ids.map(id => ({ id, label: id, iconId: id, group: "transform" })));
  const closed = buildUtilityRibbonSegments(nodes, []), open = buildUtilityRibbonSegments(nodes, ["group:transform"]);
  expect(closed.map(segment => segment.kind)).toEqual(["picker"]);
  expect(open.map(segment => segment.kind)).toEqual(["picker", "utilities"]);
  expect(open.flatMap(segment => segment.kind === "utilities" ? segment.items.map(item => item.id) : [])).toEqual(ids);
  const script = readFileSync(new URL("./geometry-acceptance.ts", import.meta.url), "utf8");
  expect(script).toContain('[id$=".group.group:transform"]');
});

test("keyboard option reading follows the listbox active descendant", () => {
  const dom = new JSDOM('<div role="listbox" tabindex="-1" aria-activedescendant="ellipse"><div role="option" id="rectangle">Rectangle</div><div role="option" id="ellipse">Ellipse</div></div>', { runScripts: "outside-only" });
  const list = dom.window.document.querySelector<HTMLElement>('[role="listbox"]')!;
  list.focus();
  expect(dom.window.document.activeElement?.textContent?.trim()).toBe("RectangleEllipse");
  expect(dom.window.eval(`(${activeOptionLabel.toString()})()`)).toBe("Ellipse");
  list.setAttribute("aria-activedescendant", "rectangle");
  expect(dom.window.eval(`(${activeOptionLabel.toString()})()`)).toBe("Rectangle");
  dom.window.close();
});

test("mobile smoke switches the two source-declared tabs of the flat window stack", () => {
  const editor = readFileSync(resolve("✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🦀️.rs"), "utf8");
  const mode = readFileSync(resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/📥️mode-template-drop-and-contexts/🟦️.tsx"), "utf8");
  const dock = readFileSync(resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/⚓️dock/🟦️.tsx"), "utf8");
  const script = readFileSync(new URL("./mobile-acceptance.ts", import.meta.url), "utf8");
  expect(editor).toContain('["Model".into(), "Icon".into()]');
  expect(mode).toContain('children: orderedWindows');
  expect(mode).toContain('activeWindowId: (activeWindowId && orderedWindowIds.includes(activeWindowId) ? activeWindowId : orderedWindowIds[0])');
  expect(dock).toContain('role="tab"');
  expect(script).toContain('await openView(page, "Icon")');
  expect(script).toContain('await openView(page, "Model")');
});
