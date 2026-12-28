import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import postcss from "postcss";
import fixture from "./cad-pane-touch.instances.json";

const css = await Bun.file("🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css").text();
const stylesheet = postcss.parse(css);
let touchMinimumPx: number | undefined;
stylesheet.walkDecls("--layout-touch-min", ({ value }) => {
  const match = /^(\d+(?:\.\d+)?)(px|rem)$/u.exec(value);
  if (match) touchMinimumPx = Number(match[1]) * (match[2] === "rem" ? 16 : 1);
});

const rules: string[] = [];
stylesheet.walkRules((rule) => {
  if (rule.selector.includes('window-pane-chrome-toggle')) rules.push(rule.toString());
});

function declaredMinimum(value: string): number {
  if (value === "var(--layout-touch-min)") return touchMinimumPx ?? 0;
  return value.endsWith("px") ? Number(value.slice(0, -2)) : 0;
}

for (const row of fixture) {
  test(row.name, () => {
    const host = new JSDOM(`<main data-ui-device="${row.device}"><section data-slot="mode" data-mobile="${row.mobile}">
      <button data-slot="window-pane-chrome-toggle" aria-label="Actions"></button>
      <button data-slot="window-pane-chrome-toggle" aria-label="Search"></button>
      <div data-slot="window-body"></div>
    </section></main>`);
    const doc = host.window.document;
    const style = doc.createElement("style");
    style.textContent = rules.join("\n");
    doc.head.append(style);
    for (const name of ["Actions", "Search"]) {
      const button = doc.querySelector(`button[aria-label="${name}"]`)!;
      const computed = host.window.getComputedStyle(button);
      expect(declaredMinimum(computed.minWidth)).toBeGreaterThanOrEqual(row.minimum);
      expect(declaredMinimum(computed.minHeight)).toBeGreaterThanOrEqual(row.minimum);
    }
    expect(host.window.getComputedStyle(doc.querySelector('[data-slot="window-body"]')!).minWidth).toBe("");
    host.window.close();
  });
}
