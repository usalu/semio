import { bundleRoot as root, volleyballAliases } from "../../🏗️builder/🌐️vite/🔗️aliases.ts";

/** 📱️ The release browser journeys require a serving site. */
export const viewportTestFile = "../../🧪️tests/📱️viewports/🟦️.ts";

/** 🧪️ Vitest for volleyball site tests that run without a published site. */
export default {
  root,
  resolve: { alias: volleyballAliases, dedupe: ["react", "react-dom"] },
  test: {
    root,
    name: "@teaching/volleyball-site",
    mode: "test",
    environment: "node",
    include: ["../../🧪️tests/*/🟦️.ts"],
    exclude: ["../../🧪️tests/🎚️config/🟦️.ts", viewportTestFile, "**/node_modules/**"],
    passWithNoTests: false,
  },
};
