import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const testRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");

/** 📸️ Runs the committed Remodel example tests and the cross-language schema fixture oracle. */
export default defineConfig({
  root: testRoot,
  test: {
    root: testRoot,
    name: "@semio-tech/remodel-js",
    environment: "node",
    server: { deps: { external: [/\/📋️data\/📥️load\/🟨️\.mjs$/] } },
    include: ["🧪️tests/🌐️browser/🧪️tests/🟦️.ts", "🧪️tests/🧭️dev-route/🟦️.ts", "📦️packages/🟦️typescript/🧪️tests/🔬️declaration/🟦️.ts", "🗿️artifacts/**/📚️examples/**/🧪️tests/🧩️example/🟦️.ts", "🗿️artifacts/**/🧬️schema/🧪️tests/🧩️suite/🟦️.ts"],
    passWithNoTests: false,
  },
});
