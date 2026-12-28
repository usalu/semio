/** 🍞️ Runs the shell transient notice regressions in a DOM. */
import { defineConfig } from "vitest/config";

export default defineConfig({
  test: { include: ["**/🏛️ShellHost/🍞️transient-notice/🧪️tests/🟦️.tsx"], environment: "jsdom", maxWorkers: 1 },
});
