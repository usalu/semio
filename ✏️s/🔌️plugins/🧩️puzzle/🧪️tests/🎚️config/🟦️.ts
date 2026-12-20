import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const testRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");

const root = resolve(resolve(dirname(fileURLToPath(import.meta.url)), "../../📦️packages/🟦️typescript"), "../..");

/** 🧩️ Vitest for the committed Puzzle example definition leaves and the diff schema parsers. */
export default defineConfig({
  root: testRoot,
  test: {
    root: testRoot,
    name: "@semio-tech/puzzle-js",
    environment: "node",
    include: ["🧪️tests/⏪️time-travel/🎲️board/🧪️tests/🟦️.ts", "🧪️tests/🧊️3d-lifecycle/🧪️tests/🟦️.ts", "🧪️tests/🧬️mutation-schemas/🟦️.ts", "🧪️tests/📚️storybook-index/🧪️tests/🟦️.ts", "🧪️tests/🧪️transform-gesture/🟦️.ts", "🧪️tests/🚀️renderer-boot-variants/🟦️.ts", "🗿️artifacts/**/📚️examples/**/🧪️tests/🧩️example/🟦️.ts", "../../🧑‍💻dev/🧩️puzzle/🧪️tests/🔺️diff-parsers/🟦️.ts"],
    passWithNoTests: false,
  },
});
