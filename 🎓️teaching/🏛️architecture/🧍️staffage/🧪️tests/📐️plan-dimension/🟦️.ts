/** 📐️ Overall dimension of a viewpoint: the elevation labels the rig height, the plan labels the drawn depth along the paper's vertical axis (the 0.52 m gas-hob plate), never the elevation height. The subject reads the dimension items of the drawing scene, jsdom reads the written SVG.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://github.com/jsdom/jsdom
 */
import { JSDOM } from "jsdom";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, Viewpoint } from "../../🧬️schema/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";

const DENOMINATOR = 50;
const hob: Asset = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(["gas-hob"]))).assets.find((a) => a.id === "gas-hob")!;

function sceneOf(viewpoint: Viewpoint) {
  const selector = { kind: "scale", scale: { denominator: DENOMINATOR } } as const;
  const state = evaluate(hob, { kind: "pose", pose: hob.presentation.defaultPose }, selector);
  const o = defaultDepictionOptions("realistic", "dark-line", "en", DENOMINATOR, viewpoint);
  return depict(state, { ...o, representation: selector, annotations: { ...o.annotations, legend: false } });
}

type Measured = { quantity: string; value: number; label: string; spanM: number };
const round = (value: number, digits: number): number => Number(value.toFixed(digits));
const mmPerM = 1000 / DENOMINATOR;

function checked(measured: Measured, quantity: string, expectedM: number, spanDigits: number): Measured {
  if (measured.quantity !== quantity) throw new Error(`quantity ${measured.quantity}, expected ${quantity}`);
  if (Math.abs(measured.value - expectedM) >= 0.0005) throw new Error(`value ${measured.value}, catalog ${expectedM}`);
  if (measured.label !== `${expectedM.toFixed(2)} m`) throw new Error(`label ${measured.label}, catalog ${expectedM.toFixed(2)} m`);
  if (Math.abs(measured.spanM - expectedM) >= 0.5 * 10 ** -spanDigits) throw new Error(`span ${measured.spanM} m, catalog ${expectedM}`);
  return { ...measured, value: round(measured.value, 3), spanM: round(measured.spanM, spanDigits) };
}

function fromScene(viewpoint: Viewpoint): Measured {
  const items = sceneOf(viewpoint).layers.flatMap((layer) => layer.items);
  const find = (id: string) => items.find((item) => item.id === id)!;
  const pathOf = (id: string) => {
    const item = find(id);
    if (item.kind !== "path") throw new Error(`${id} is not a path`);
    return item;
  };
  const y = (id: string): number => {
    const first = pathOf(id).commands[0]!;
    if (first.op !== "M" && first.op !== "L") throw new Error(`${id} does not start with a point`);
    return first.y;
  };
  const line = { value: pathOf("dimension:line").value! };
  const label = items.filter((item) => item.kind === "text").map((item) => (item as { text: string }).text).find((text) => / m$/u.test(text))!;
  return { quantity: line.value.quantity, value: line.value.value, label, spanM: (y("dimension:extension-bottom") - y("dimension:extension-top")) / mmPerM };
}

function fromSvg(viewpoint: Viewpoint): Measured {
  const document = new JSDOM(writeSvg(sceneOf(viewpoint)), { contentType: "image/svg+xml" }).window.document;
  const line = document.getElementById("dimension-line")!;
  const y = (id: string): number => Number(/^M[\d.-]+ ([\d.-]+)L/u.exec(document.getElementById(id)!.getAttribute("d")!)![1]);
  const label = [...document.querySelectorAll("text")].map((t) => t.textContent ?? "").find((t) => / m$/u.test(t))!;
  return { quantity: line.getAttribute("data-quantity")!, value: Number(line.getAttribute("data-value")), label, spanM: (y("dimension-extension-bottom") - y("dimension-extension-top")) / mmPerM };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "elevation-height": {
      subject: () => ({ projection: checked(fromScene("elevation"), "height", hob.dimensions.heightM, 3) }),
      oracle: () => ({ projection: checked(fromSvg("elevation"), "height", hob.dimensions.heightM, 3) }),
    },
    "plan-depth": {
      subject: () => ({ projection: checked(fromScene("plan"), "depth", hob.dimensions.depthM, 2) }),
      oracle: () => ({ projection: checked(fromSvg("plan"), "depth", hob.dimensions.depthM, 2) }),
    },
  },
});
