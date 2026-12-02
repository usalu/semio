import { defineConfig } from "vitest/config";
export default defineConfig({
  test: { environment: "jsdom", include: ["🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/shared-border.test.ts"] }
});
