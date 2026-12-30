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
    include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️SiteNavigation/🧪️tests/navigation.test.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🧪️tests/notice.test.tsx", "🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/{🟦️.,*.test.}tsx"],
    testTimeout: 45000,
  },
});
