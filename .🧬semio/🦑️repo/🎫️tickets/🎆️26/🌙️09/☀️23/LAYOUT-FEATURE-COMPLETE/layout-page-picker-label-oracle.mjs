/** 🏷️ Checks live Layout page labels against Testing Library’s accessibility tree. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { getByRole, getAllByRole } from "@testing-library/dom";
import { JSDOM } from "jsdom";

const root = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const text = path => readFileSync(path, "utf8");
const fixture = JSON.parse(text(join(root, "🧪️tests/🔬️unit/page-picker-duplicate-labels.json")));
const terms = text(join(root, "🗣️terminology/🦀️.rs"));
const viewer = text(join(root, "../👁️viewer/🦀️.rs"));
assert.match(viewer, /page_navigation_labels\(doc\.snapshot\.pages\.iter\(\)\.map\(\|page\| page\.name\.as_str\(\)\), label\)/u, "The viewer should expose the same distinguishable page names as the editor");
const app = text(join(root, "🕹️layout-play-app/🦀️.rs"));
const activeText = text(join(root, "🪧️window-engagement-and-labels/🦀️.rs"))
  .match(/pub fn layout_active_page_text[\s\S]*?\n\}/u)?.[0];
const model = text(join(root, "../🧬️schema/🦀️.rs"));
const extract = (name, source) => source.match(new RegExp("(?:pub )?fn " + name + "\\b[\\s\\S]*?\\n\\}", "u"))?.[0];
const helper = extract("page_navigation_labels", model);
const wrapper = extract("page_navigation_labels", terms).replace("semio_s_artifact_layout_layout_model::", "labels::");
assert.ok(helper && activeText && extract("page_display_name", model));
const code = [
  "struct LayoutLabels { page: String }",
  "struct Page { id: String, name: String }",
  "struct LayoutSnapshot { pages: Vec<Page> }",
  "mod labels {", extract("page_display_name", model), helper, "}",
  wrapper,
  activeText,
  "fn main() { let mut args=std::env::args().skip(1); let labels=LayoutLabels { page:args.next().unwrap() }; let names=args.collect::<Vec<_>>();",
  "for label in page_navigation_labels(names.iter().map(String::as_str),&labels) { println!(\"{}\",label); }",
  "let document=LayoutSnapshot { pages:names.into_iter().enumerate().map(|(i,name)|Page{id:i.to_string(),name}).collect() };",
  "for page in &document.pages { println!(\"{}\", layout_active_page_text(&document,&page.id,&labels).unwrap()); }}",
].join("\n");
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
mkdirSync(generated, { recursive: true });
const out = mkdtempSync(join(generated, "pl-"));
const rust = process.env.RUSTC ?? join(homedir(), ".cargo", "bin", "rustc");
const exe = join(out, process.platform === "win32" ? "labels.exe" : "labels");
try {
  const file = join(out, "label.rs");
  writeFileSync(file, code);
  execFileSync(rust, ["--edition=2024", "-Awarnings", file, "-o", exe], { stdio: "inherit" });
  for (const [language, word] of Object.entries(fixture.locales)) {
    for (const row of fixture.cases) {
      const output = execFileSync(exe, [word, ...row.titles], { encoding: "utf8" }).slice(0, -1).split(/\r?\n/u);
      const labels = output.slice(0, fixture.ids.length);
      const announcements = output.slice(fixture.ids.length);
      assert.deepEqual(announcements, labels, row.name + " " + language + " status");
      const dom = new JSDOM('<div role="listbox"></div><p role="status" aria-live="polite" aria-atomic="true"></p>');
      const list = getByRole(dom.window.document.body, "listbox");
      const status = getByRole(dom.window.document.body, "status");
      assert.equal(labels.length, fixture.ids.length);
      for (const [index, label] of labels.entries()) {
        const option = dom.window.document.createElement("button");
        option.setAttribute("role", "option");
        option.textContent = label;
        option.dataset.value = fixture.ids[index];
        list.append(option);
      }
      const buttons = getAllByRole(list, "option");
      assert.equal(buttons.length, fixture.ids.length);
      for (const [index, label] of row.expected[language].entries()) {
        const option = getByRole(list, "option", { name: label.trim() });
        option.focus();
        assert.equal(dom.window.document.activeElement, option);
        assert.equal(option.dataset.value, fixture.ids[index]);
        const previous = status.textContent;
        status.textContent = announcements[index];
        assert.notEqual(status.textContent, previous);
      }
      dom.window.close();
    }
  }
  assert.ok(app.includes("page_navigation_labels(doc.snapshot.pages.iter().map(|page| page.name.as_str()), labels)"));
  assert.match(app, /id: format!\("layout-page-\{\}", page.id\),\s*value: page.id.clone\(\),\s*label,/u);
  const chrome = text("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎮️Engagement/🟦️.tsx");
  assert.ok(chrome.includes('data-slot="engagement-status" role="status" aria-live="polite" aria-atomic="true"'));
  const ts = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers");
  assert.match(text(join(ts, "🎚️measure-controls/🟦️.tsx")), /measure\.items\.map\(\(item\) => \(\s*<SelectItem[^>]+value=\{item\.value\}[^>]*>\s*\{item\.label\}/u);
  assert.match(text(join(ts, "🪟️window-panes/🎚️window-measures/🟦️.tsx")), /const taggedOnAction = \(action: ActionDescriptor\).*args: \{ \.\.\.\(action\.args as object \| undefined\), windowId \}/u);
} finally {
  rmSync(out, { recursive: true, force: true });
}
console.log("Testing Library resolved all four choices by name and focus and observed distinct live statuses in eight EN/DE cases.");
