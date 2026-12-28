import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  resolve: { alias: { "bun:test": "vitest" } },
  server: { fs: { strict: false } },
  test: {
    globals: true,
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗃️browser-documents/🧪️tests/🧩️component/🟦️.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/overlay-roots.test.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/overlay-cover.test.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🗺️element-host-registry/🟦️.tsx"],
  },
});
