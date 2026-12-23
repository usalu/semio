/** 🚧️ Law: a drawing lives in the store of the draw component; every other process reads it in pages from there and never from a drawing store of its own. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../../../../../../../", import.meta.url));
const flow = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/";
const generation = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
/** 🏠️ The owner: the store, its bridge and the draw component. */
const owner = [flow + "🖍️drawing/", flow + "📦️packages/", "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/"];
/** 🧮️ Hosts that evaluate operators in their own process and therefore own what they read: headless generation2d export and inference, and the flow wasm host. */
const evaluators = [generation + "🚪️io/🦀️.rs", generation + "🚪️io/📝️text/📸️snapshot/🦀️.rs", flow + "🕸️wasm/"];
const store = /\b(render_scene_json|export_svg_json|export_pdf_json|with_drawing_kernel|read_owned_drawing_scenes)\b/;
const skipped = new Set(["🧪️tests", "target", "node_modules", "dist", "📦️packages"]);

const sources = (folder: string): string[] =>
  readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    if (entry.isDirectory()) return skipped.has(entry.name) || entry.name.startsWith(".") ? [] : sources(join(folder, entry.name));
    return entry.name.endsWith(".rs") ? [join(folder, entry.name)] : [];
  });

test("no process outside the draw component reads a drawing store it did not fill", () => {
  const files = ["✏️s", "🧰️framework"].flatMap((top) => sources(join(root, top)));
  expect(files.length).toBeGreaterThan(1000);
  const reaching = files
    .map((file) => [relative(root, file).replaceAll("\\", "/"), readFileSync(file, "utf8")] as const)
    .filter(([path]) => ![...owner, ...evaluators].some((allowed) => path.startsWith(allowed)))
    .filter(([, source]) => store.test(source.replace(/\/\/.*$/gm, "")))
    .map(([path]) => path);
  expect(reaching).toEqual([]);
}, 120_000);
