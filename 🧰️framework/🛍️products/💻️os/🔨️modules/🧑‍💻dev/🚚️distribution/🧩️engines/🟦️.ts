/** 🧩️ The staged inputs one distribution build asks for: everything but the engines it leaves out, so none of those is built or requested. */
import { join } from "node:path";
import { frameworkOsViteArtifactInputsV1, frameworkOsViteArtifactPathsV1 } from "../../🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { frameworkOsEngineDeliveriesV1, frameworkOsSelectedEngineDeliveriesV1, frameworkOsEngineFacetV1 } from "../../🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { declaredEnginesV1, omittedEnginesV1 } from "../../⚙️engine/🧭️omission/🟦️.ts";

/** 🎛️ Applies a site's declared engines unless the caller explicitly selected engines. */
export function siteEngineEnvironmentV1(site: unknown, environment: Readonly<Record<string, string | undefined>>, fallback?: readonly string[]): Readonly<Record<string, string | undefined>> {
  if (environment.SEMIO_SITE_ENGINES !== undefined) return environment;
  if (site === undefined) site = {};
  if (site === null || typeof site !== "object" || Array.isArray(site)) throw new Error("Invalid site declaration");
  const declared = (site as { engines?: unknown }).engines;
  const engines = declared === undefined ? fallback : declared;
  if (engines === undefined) return environment;
  if (!Array.isArray(engines) || engines.some(engine => typeof engine !== "string")) throw new Error("Invalid site engines");
  omittedEnginesV1(engines);
  return { ...environment, SEMIO_SITE_ENGINES: engines.join(",") };
}

/** 🎯️ Freezes a source-owned engine roster for graph prerequisites and the matching target environment. */
export function distributionGraphEngineSelectionV1(site: unknown, fallback?: readonly string[]): Readonly<{ selected: readonly string[] | undefined; environment: Readonly<Record<string, string>>; includeFlow: boolean }> {
  const selected = declaredEnginesV1(siteEngineEnvironmentV1(site, {}, fallback));
  const environment: Record<string, string> = selected === undefined ? {} : { SEMIO_SITE_ENGINES: selected.join(",") };
  return Object.freeze({ selected, environment: Object.freeze(environment), includeFlow: !omittedEnginesV1(selected).includes("flow") });
}

/** 🧱️ Where each engine package specifier stands in a distribution: the file its chunk rule names, whether the engine ships or a refusing module takes its place. */
export function distributionEngineModulesV1(productsRoot: string, mode: "prototype" | "release"): Readonly<Record<string, string>> {
  const flow = frameworkOsViteArtifactPathsV1(productsRoot, mode).flow;
  return Object.freeze({
    ...Object.fromEntries(frameworkOsEngineDeliveriesV1(productsRoot, { version: 1, mode, facet: "distribution" }).map(row => [row.packageName, row.entry])),
    "@semio-tech/flow-core": join(flow, "flow_core.js"),
    "@semio-tech/flow-core/🌐️flow-browser.js": join(flow, "🌐️browser/🟨️.js"),
  });
}

export function distributionArtifactInputsV1(productsRoot: string, mode: "prototype" | "release", environment: Readonly<Record<string, string | undefined>>, browserSessionFactories?: unknown, omitUndeclaredGraph = false, variant?: string) {
  const facet = browserSessionFactories === undefined ? "distribution" : frameworkOsEngineFacetV1(browserSessionFactories);
  const selected = declaredEnginesV1(environment);
  const omitted: readonly string[] = omittedEnginesV1(selected, omitUndeclaredGraph);
  const absent = new Set([
    ...frameworkOsEngineDeliveriesV1(productsRoot, { version: 1, mode, facet }).filter(row => omitted.includes(row.id)).map(row => row.request.path),
    ...(omitted.includes("flow") ? [frameworkOsViteArtifactPathsV1(productsRoot, mode).flow] : []),
  ]);
  return [...frameworkOsViteArtifactInputsV1(productsRoot, { version: 1, mode, renderer: "react", command: "build", engines: facet }).filter(row => !absent.has(row.path)), ...(variant === undefined ? [] : frameworkOsSelectedEngineDeliveriesV1(productsRoot, {version:1,mode,variant}).map(row => row.request))];
}
