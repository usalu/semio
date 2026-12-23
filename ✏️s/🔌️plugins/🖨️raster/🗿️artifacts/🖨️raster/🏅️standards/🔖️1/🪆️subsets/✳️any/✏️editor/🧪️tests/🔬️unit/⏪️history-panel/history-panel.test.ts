/** ⏪️ The raster history laws against the sources: the framework appends the panel to every app, raster declares no rival, and every listed command is registered with its English and German label. */
import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import law from "./fixture.json";

const editor = join(import.meta.dir, "../../..");
let root = import.meta.dir;
while (!Bun.file(join(root, "bunfig.toml")).size && dirname(root) !== root) root = dirname(root);
const read = (path: string) => readFileSync(join(root, path), "utf8");
const assembly = readFileSync(join(editor, "🔌️app-assembly/🦀️.rs"), "utf8");
const layout = read("🧰️framework/🔨️modules/🖱️ui/📜️declaration/📐️layout/🧭️layout-contract/📋️context-menu-requests-and-panel-tabs/🦀️.rs");
const builder = read("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🧩️app/🏗️try-build-definition/🦀️.rs");

describe("the raster history panel", () => {
  it("is the framework's, appended to every app under the shared ids", () => {
    expect(layout).toContain(`FRAMEWORK_PANEL_TAB_HISTORY_ID: &str = "${law.tabId}"`);
    expect(layout).toContain(`FRAMEWORK_HISTORY_BODY_KEY: &str = "${law.bodyKey}"`);
    expect(layout).toContain(`FRAMEWORK_PANEL_TAB_HISTORY_LABEL: &str = "${law.label.en}"`);
    expect(builder).toContain("panel_tab_ids.insert(semio_ui_layout::layout::FRAMEWORK_PANEL_TAB_HISTORY_ID");
    expect(builder).toContain(`"${law.label.de}"`);
    expect(assembly).not.toContain(law.tabId);
    expect(assembly).not.toContain("FRAMEWORK_HISTORY_BODY_KEY");
  });

  it.each(Object.entries(law.commands))("names %s in both languages", (id, label) => {
    expect(assembly).toContain(`"${id}", LocalizedLabel::native("${label.en}", "${label.de}")`);
    expect(label.en.length * label.de.length).toBeGreaterThan(0);
  });
});
