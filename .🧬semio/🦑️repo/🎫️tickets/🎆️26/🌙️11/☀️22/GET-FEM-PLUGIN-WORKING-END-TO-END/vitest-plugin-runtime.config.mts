/** 🧪️ Runs only the PluginRuntime topic suites (job admission, lanes, settle continuations) from the checkout root, for the job-step lane fix of this ticket. */
import { defineConfig } from "vitest/config";

export default defineConfig({
  root: "C:/semio",
  test: {
    include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔌️plugin-runtime-suite/🟦️.tsx"],
    environment: "node",
  },
});
