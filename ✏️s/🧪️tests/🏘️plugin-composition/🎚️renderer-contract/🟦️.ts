import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";
import rendererConfig from "@semio-tech/framework-renderer-react/testing/config";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const workspaceRequire = createRequire(resolve(root, "../../../package.json"));
const reactAliases = ["react", "react-dom"].map(name => ({
  find: name,
  replacement: dirname(workspaceRequire.resolve(name + "/package.json")).replaceAll("\\", "/"),
}));
const inheritedAliases = rendererConfig.resolve?.alias ?? [];
const aliases = Array.isArray(inheritedAliases) ? inheritedAliases :
  Object.entries(inheritedAliases).map(([find, replacement]) => ({ find, replacement }));
const puzzleWasm = "\0semio-puzzle-wasm-session-double";

/** 🖼️ Vitest for the laws where one plugin meets the real renderer; plugins may not import renderer internals, so these live where plugins may meet. */
export default defineConfig({
  ...rendererConfig,
  root,
  resolve: {
    ...rendererConfig.resolve,
    alias: [...reactAliases, ...aliases],
  },
  cacheDir: `${rendererConfig.cacheDir}-composition`,
  plugins: [...(rendererConfig.plugins ?? []), {
    name: "puzzle-wasm-session-double",
    resolveId: (id) => id === "@semio-tech/puzzle-wasm" ? puzzleWasm : undefined,
    load: (id) => id === puzzleWasm ? 'throw new Error("Board session registration must not load Puzzle WASM");' : undefined,
  }],
  test: {
    ...rendererConfig.test,
    root,
    name: "plugin-composition-renderer-contract",
    include: ["🛍️layout-canvas-catalogue/🟦️.ts", "🪪️puzzle-board-session-factory/🟦️.ts", "🥽️puzzle-brush-mesh-upload/🟦️.ts", "🗺️gismap-mounted-probe/🟦️.ts", "🗺️gismap-inference-panel/🟦️.tsx"],
    includeSource: [],
    passWithNoTests: false,
    testNamePattern: undefined,
  },
});
