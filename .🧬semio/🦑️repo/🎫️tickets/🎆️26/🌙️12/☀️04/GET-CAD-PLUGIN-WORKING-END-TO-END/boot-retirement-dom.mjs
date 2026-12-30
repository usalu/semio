import { JSDOM } from "jsdom";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/🟦️.ts", "utf8");
const fault = source.match(/function renderFault\([\s\S]*?\n\}/)?.[0];
const retirement = source.match(/retirement = transport\.retirement\.then\((\(\) => \{[\s\S]*?\})\);/)?.[1];
if (!fault || !retirement) throw Error("Source seam changed");
const transpiler = new Bun.Transpiler({ loader: "ts" });
const render = new Function("document", "browserFaultBannerTextV1", transpiler.transformSync(fault) + "; return renderFault; ");
const retire = new Function("root", "hubDiscovery", "onRetired", "canvas", "startupFault", "options", "return (" + retirement + ")();");
const cases = JSON.parse(readFileSync(join(import.meta.dirname, "boot-retirement-cases.json"), "utf8"));
let failed = 0;
for (const test of cases) {
  const dom = new JSDOM("<main id='root'><canvas></canvas></main>");
  const root = dom.window.document.getElementById("root");
  const canvas = root.querySelector("canvas");
  const startupFault = test.fault ? render(dom.window.document, () => "Graphics failure")(root, "gpu.unavailable", "No adapter") : undefined;
  if (test.replacement) root.innerHTML = "<section id='replacement'></section>";
  const controller = new AbortController();
  if (test.cancel) controller.abort();
  await Promise.resolve().then(() => retire(root, null, () => {}, canvas, startupFault, { signal: controller.signal }));
  const actual = root.querySelector('[role="alert"]') ? "alert" : root.querySelector("#replacement") ? "replacement" : root.childElementCount ? "other" : "empty";
  console.log(test.name, actual === test.expected ? "PASS" : "FAIL", actual);
  if (actual !== test.expected) failed++;
  dom.window.close();
}
process.exitCode = failed ? 1 : 0;
