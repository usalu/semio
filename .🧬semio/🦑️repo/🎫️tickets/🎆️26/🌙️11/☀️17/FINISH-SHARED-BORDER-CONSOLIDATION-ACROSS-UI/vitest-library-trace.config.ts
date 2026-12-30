import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  resolve: { alias: { "bun:test": "vitest" } },
  server: { fs: { strict: false } },
  plugins: [{ name: "trace-library-errors", transform(code,id){
    if (id.includes("🌐️browser-store") || id.includes("🚪️opening")) return code.replaceAll("throw new BrowserStoreErrorV1(", "throw new BrowserStoreErrorV1(").replaceAll("throw error;", "console.error(error);throw error;").replaceAll('throw new BrowserStoreErrorV1("failed")','throw new Error(new Error("failure").stack)');
  }}],
  test: {
    globals: true,
    server: { deps: { external: [/🌊️flow.*🌐️browser.*🏃️runtime/] } },
    environment: "jsdom",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component/{🟦️.,*.test.}tsx"],
    testTimeout: 45000,
  },
});
