/** 🏷️ A property row's label shares its line with a field: it wraps in the room left to it instead of being cut off. The compiled
 * stylesheet decides, so the law reads what the label's own classes do. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { renderToStaticMarkup } from "react-dom/server";
import { compile } from "@tailwindcss/node";
import { describe, expect, it } from "vitest";
import { TreeItem } from "../../🍃️item/🟦️.tsx";
import cases from "./🧫️fixtures/🔣️.json";

const cssPath = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../🎨️styling/🖌️ui/🎨️.css");

describe("Tree property row label", () => {
  it.each(cases)("wraps $label ($locale)", async ({ label }) => {
    const markup = renderToStaticMarkup(<TreeItem id="row" label={<span>{label}</span>} layoutKind="property"><input /></TreeItem>);
    const host = new DOMParser().parseFromString(markup, "text/html");
    const element = host.querySelector('[data-slot="tree-label"]')!;
    expect(element.textContent).toBe(label);
    const compiler = await compile(readFileSync(cssPath, "utf8"), { base: dirname(cssPath), onDependency: () => {} });
    const compiled = compiler.build([...element.classList]);
    const rules = [...element.classList].flatMap((name) => compiled.split("\n\n").join("\n").match(new RegExp(`\\.${name.replace(/[^\w-]/g, "\\\\$&")} \\{[^}]*\\}`, "g")) ?? []);
    expect(rules.length).toBeGreaterThan(0);
    expect(rules.join("\n")).not.toMatch(/white-space:\s*nowrap|text-overflow/);
  });
});
