import { defineConfig } from "vitest/config";

export default defineConfig({
  test: { include: ["🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧪️createturnoutcomebroadcast/🟦️.ts"], environment: "node", maxWorkers: 1 },
});
