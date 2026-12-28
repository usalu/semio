import { fileURLToPath } from "node:url";
import type { OwnedBuildPlugin } from "../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
import { omittedEngineMessageV1, OPTIONAL_ENGINES_V1, type OptionalEngineV1 } from "../🟦️.ts";

const STUB = "\0semio-omitted-engine:";
const GRAPH_HOST = STUB + "graph-host";
const GRAPH_HOST_MODULE = fileURLToPath(new URL("../🕸️graph-unavailable/🟦️.tsx", import.meta.url));
const GRAPH_SOURCE_MODULE = fileURLToPath(new URL("../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust/🟦️.tsx", import.meta.url));

/** 🔌️ Vite: the loader flags of the omitted engines, and a refusing module in place of their packages so a build needs none of them. `modules` names the module id a specifier stands at, so a bundle layout still owns its chunk. */
export function omittedEnginesVitePluginV1(omitted: readonly OptionalEngineV1[], modules: Readonly<Record<string, string>> = {}): OwnedBuildPlugin {
  const stubs = new Map<string, OptionalEngineV1>();
  return {
    name: "semio-omitted-engines",
    enforce: "pre",
    config: () => ({ define: Object.fromEntries((Object.keys(OPTIONAL_ENGINES_V1) as OptionalEngineV1[]).map((engine) => [`import.meta.env.VITE_SEMIO_WITHOUT_${engine.toUpperCase()}`, JSON.stringify(omitted.includes(engine))])) }),
    resolveId(id: string) {
      const engine = omitted.find((name) => id === OPTIONAL_ENGINES_V1[name] || id.startsWith(OPTIONAL_ENGINES_V1[name] + "/"));
      if (engine === undefined) return undefined;
      if (engine === "graph" && id === OPTIONAL_ENGINES_V1.graph + "/index") return GRAPH_HOST;
      const module = modules[id] ?? STUB + engine;
      stubs.set(module, engine);
      return module;
    },
    load(id: string) {
      if (id === GRAPH_HOST) return `export * from ${JSON.stringify(GRAPH_SOURCE_MODULE)}; export { OmittedNodeGraphHost as NodeGraphHost } from ${JSON.stringify(GRAPH_HOST_MODULE)};`;
      const engine = stubs.get(id);
      return engine === undefined ? undefined : `throw new Error(${JSON.stringify(omittedEngineMessageV1(engine))});\nexport default undefined;`;
    },
  };
}
