/** 🧩️ The staged inputs one distribution build asks for: everything but the engines it leaves out, so none of those is built or requested. */
import { join } from "node:path";
import { frameworkOsViteArtifactInputsV1, frameworkOsViteArtifactPathsV1 } from "../../🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { frameworkOsEngineDeliveriesV1 } from "../../🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { declaredEnginesV1, omittedEnginesV1 } from "../../⚙️engine/🧭️omission/🟦️.ts";

/** 🧱️ Where each engine package specifier stands in a distribution: the file its chunk rule names, whether the engine ships or a refusing module takes its place. */
export function distributionEngineModulesV1(productsRoot: string, mode: "prototype" | "release"): Readonly<Record<string, string>> {
  const flow = frameworkOsViteArtifactPathsV1(productsRoot, mode).flow;
  return Object.freeze({
    ...Object.fromEntries(frameworkOsEngineDeliveriesV1(productsRoot, { version: 1, mode, facet: "distribution" }).map(row => [row.packageName, row.entry])),
    "@semio-tech/flow-core": join(flow, "flow_core.js"),
    "@semio-tech/flow-core/🌐️flow-browser.js": join(flow, "🌐️browser/🟨️.js"),
  });
}

export function distributionArtifactInputsV1(productsRoot: string, mode: "prototype" | "release", environment: Readonly<Record<string, string | undefined>>) {
  const omitted: readonly string[] = omittedEnginesV1(declaredEnginesV1(environment));
  const absent = new Set([
    ...frameworkOsEngineDeliveriesV1(productsRoot, { version: 1, mode, facet: "distribution" }).filter(row => omitted.includes(row.id)).map(row => row.request.path),
    ...(omitted.includes("flow") ? [frameworkOsViteArtifactPathsV1(productsRoot, mode).flow] : []),
  ]);
  return frameworkOsViteArtifactInputsV1(productsRoot, { version: 1, mode, renderer: "react", command: "build", engines: "distribution" }).filter(row => !absent.has(row.path));
}
