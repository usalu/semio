import { frameworkOsViteArtifactInputsV1, frameworkOsViteArtifactPathsV1 } from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { browserToolDeliveriesV1 } from "../../🌐️browser-tools/🟦️.ts";
import type { NativeSiteOutputV1 } from "../🎫️generation/🟦️.ts";

/** 🧰️ Selects actual registered producers for the exact release Vite input roster. */
export function nativeBrowserSiteInputsV1(products: string, inputs: readonly NativeSiteOutputV1[]): Readonly<{ engines: readonly string[]; canvas: readonly NativeSiteOutputV1[] }> {
  const paths = frameworkOsViteArtifactPathsV1(products, "release");
  const canvas = paths.canvas.map(tree => ({ path: tree.root, owner: tree.owner }));
  const fonts = frameworkOsViteArtifactInputsV1(products, { version: 1, mode: "release", renderer: "react", command: "serve", engines: "none" });
  const actual = new Map(inputs.map(row => [row.path, row.owner]));
  const matching = (row: NativeSiteOutputV1) => actual.get(row.path) === row.owner;
  const engineRows = browserToolDeliveriesV1(products, "release").filter(row => matching(row.request));
  if (actual.size !== inputs.length || fonts.length !== 1 || !canvas.length || ![...fonts, ...canvas].every(matching) ||
      fonts.length + canvas.length + engineRows.length !== inputs.length) {
    throw Error("Exact registered native browser-site producers required");
  }
  return Object.freeze({ engines: Object.freeze(engineRows.map(row => row.id)), canvas: Object.freeze(canvas.map(row => Object.freeze(row))) });
}
