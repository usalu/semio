import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  resolve: { alias: { "bun:test": "vitest" } },
  server: { fs: { strict: false } },
  test: {
    globals: true,
    server: { deps: { external: [/🌊️flow.*🌐️browser.*🏃️runtime/] } },
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪟️spawned-program-session/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/🧪️tests/👻️catalogue-drop/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🌍️world3d-picking-and-previews/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧲️palette-drop/🧪️tests/🟦️.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🖱️input-contract/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖱️world3d-interaction/🟦️.tsx"],
    testTimeout: 30000,
  },
});
