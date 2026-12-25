/** 🕸️ The Layout variant's build configuration with the engines a plain-canvas editor never loads left out, in the page and in its workers, so no engine wasm has to exist. */
import base from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/📏️layout/🏗️builder/🌐️vite/🟦️.ts";
import { omittedEnginesVitePluginV1, OPTIONAL_ENGINES_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/⚙️engine/🧭️omission/🟦️.ts";

const graph = {
  name: "layout-site-without-graph-engine",
  enforce: "pre" as const,
  resolveId: (id: string) => (id.startsWith("@semio-tech/framework-os-node-graph-rs/framework_os_node_graph") ? "\0layout-site-graph" : undefined),
  load: (id: string) => (id === "\0layout-site-graph" ? 'throw new Error("This build does not include the graph engine. / Diese Ausgabe enthält die Graph-Engine nicht.");\nexport default undefined;' : undefined),
};

export default async (environment: Parameters<typeof base>[0]) => {
  const config = (await base(environment)) as any;
  const workers = config.worker.plugins, output = config.build?.rollupOptions?.output;
  for (const key of ["chunkFileNames", "entryFileNames"]) { const names = output?.[key]; if (typeof names === "function") output[key] = (chunk: any) => (chunk.moduleIds.some((id: string) => id.includes("layout-site-graph")) ? "🧶️bundles/graph-omitted.js" : names(chunk)); }
  return { ...config, plugins: [graph, ...config.plugins], worker: { ...config.worker, plugins: () => [graph, omittedEnginesVitePluginV1(Object.keys(OPTIONAL_ENGINES_V1) as never), ...workers()] } };
};
