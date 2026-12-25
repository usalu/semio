/** 🧭️ Engines a build leaves out: a product that declares what it needs ships no other optional engine, and asking for one says so. */

import type { OwnedBuildPlugin } from "../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";

/** 🧩️ The engines only ever loaded on demand, with the packages that carry them; the node graph engine is linked statically. */
export const OPTIONAL_ENGINES_V1 = Object.freeze({
  surface: "@semio-tech/framework-surface-rs",
  editor: "@semio-tech/framework-editor-rs",
  puzzle: "@semio-tech/puzzle-wasm",
  flow: "@semio-tech/flow-core",
});
export type OptionalEngineV1 = keyof typeof OPTIONAL_ENGINES_V1;

const STUB = "\0semio-omitted-engine:";

/** ✂️ The optional engines a declaration leaves out; without a declaration the build ships all of them. */
export function omittedEnginesV1(declared: readonly string[] | undefined): readonly OptionalEngineV1[] {
  if (declared === undefined) return [];
  const known = [...Object.keys(OPTIONAL_ENGINES_V1), "graph"];
  const unknown = declared.find((engine) => !known.includes(engine));
  if (unknown !== undefined) throw new Error(`Unknown engine declaration: ${unknown}`);
  return (Object.keys(OPTIONAL_ENGINES_V1) as OptionalEngineV1[]).filter((engine) => !declared.includes(engine));
}

/** 💬️ What opening content of an omitted engine reports. */
export const omittedEngineMessageV1 = (engine: string): string =>
  `This build does not include the ${engine} engine, so this content cannot be opened here. / Diese Ausgabe enthält die ${engine}-Engine nicht, daher lässt sich dieser Inhalt hier nicht öffnen.`;

/** 🔌️ Vite: the loader flags of the omitted engines, and a refusing module in place of their packages so a build needs none of them. */
export function omittedEnginesVitePluginV1(omitted: readonly OptionalEngineV1[]): OwnedBuildPlugin {
  return {
    name: "semio-omitted-engines",
    enforce: "pre",
    config: () => ({ define: Object.fromEntries((Object.keys(OPTIONAL_ENGINES_V1) as OptionalEngineV1[]).map((engine) => [`import.meta.env.VITE_SEMIO_WITHOUT_${engine.toUpperCase()}`, JSON.stringify(omitted.includes(engine))])) }),
    resolveId(id: string) {
      const engine = omitted.find((name) => id === OPTIONAL_ENGINES_V1[name] || id.startsWith(OPTIONAL_ENGINES_V1[name] + "/"));
      return engine === undefined ? undefined : STUB + engine;
    },
    load(id: string) {
      return id.startsWith(STUB) ? `throw new Error(${JSON.stringify(omittedEngineMessageV1(id.slice(STUB.length)))});\nexport default undefined;` : undefined;
    },
  };
}
