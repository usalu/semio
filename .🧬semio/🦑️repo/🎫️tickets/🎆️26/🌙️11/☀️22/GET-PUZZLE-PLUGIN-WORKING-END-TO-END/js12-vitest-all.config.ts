import { defineConfig } from "vitest/config";

/** 🧩️ Ad-hoc Vitest run of every TypeScript test file of the Puzzle plugin, dev composition and hub composition. */
export default defineConfig({
  root: "/home/deck/semio",
  test: {
    environment: "node",
    include: ["✏️s/🔌️plugins/🧩️puzzle/**/🧪️tests/**/*.{ts,tsx}", "✏️s/🧑‍💻dev/🧩️puzzle/🧪️tests/**/*.{ts,tsx}", "🌎️hub/🧩️compositions/🧩️puzzle/**/🧪️tests/**/*.{ts,tsx}"],
    exclude: ["**/node_modules/**", "**/target/**", "**/🧫️fixtures/**", "**/🎚️config/**"],
    testTimeout: 60000,
    passWithNoTests: false,
  },
});
