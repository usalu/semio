/** 🧭️ Engines a build leaves out: a product that declares what it needs ships no other optional engine, and asking for one says so. */

/** 🧩️ The engines only ever loaded on demand, with the packages that carry them; Graph is available for explicitly scoped preview omission. */
export const OPTIONAL_ENGINES_V1 = Object.freeze({
  surface: "@semio-tech/framework-surface-rs",
  editor: "@semio-tech/framework-editor-rs",
  graph: "@semio-tech/framework-os-node-graph-rs",
  puzzle: "@semio-tech/puzzle-wasm",
  flow: "@semio-tech/flow-core",
});
export type OptionalEngineV1 = keyof typeof OPTIONAL_ENGINES_V1;

/** ✂️ The optional engines a declaration leaves out; without a declaration the build ships all of them. */
export function omittedEnginesV1(declared: readonly string[] | undefined, allowGraphOmission = false): readonly OptionalEngineV1[] {
  if (declared === undefined) return [];
  const known = Object.keys(OPTIONAL_ENGINES_V1);
  const unknown = declared.find((engine) => !known.includes(engine));
  if (unknown !== undefined) throw new Error(`Unknown engine declaration: ${unknown}`);
  return (Object.keys(OPTIONAL_ENGINES_V1) as OptionalEngineV1[]).filter((engine) => !declared.includes(engine) && (engine !== "graph" || allowGraphOmission));
}

/** 🎯️ Resolves an engine product only when its declaration selects it. */
export function selectedEngineDeliveryV1<T>(omitted: readonly OptionalEngineV1[], engine: OptionalEngineV1, resolve: () => T): T | undefined {
  return omitted.includes(engine) ? undefined : resolve();
}

/** 🧾️ The engines a build is told to ship through `SEMIO_SITE_ENGINES` (comma separated); unset declares nothing, so every engine ships. */
export const declaredEnginesV1 = (environment: Readonly<Record<string, string | undefined>>): readonly string[] | undefined =>
  environment.SEMIO_SITE_ENGINES?.split(",").filter(Boolean);

/** 💬️ What opening content of an omitted engine reports. */
export const omittedEngineMessageV1 = (engine: string): string =>
  `This build does not include the ${engine} engine, so this content cannot be opened here. / Diese Ausgabe enthält die ${engine}-Engine nicht, daher lässt sich dieser Inhalt hier nicht öffnen.`;
