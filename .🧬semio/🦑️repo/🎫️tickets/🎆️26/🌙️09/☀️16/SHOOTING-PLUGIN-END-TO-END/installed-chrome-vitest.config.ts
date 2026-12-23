import { resolve } from "node:path";
import { defineConfig } from "vitest/config";

const root = resolve(import.meta.dirname, "../../../../../../..", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine");

/** 🌐️ Runs the renderer's browser suites in the installed Google Chrome when Playwright's own Chromium is not provisioned. */
export default defineConfig({
  root,
  esbuild: { jsx: "automatic" },
  plugins: [{ name: "installed-chrome", enforce: "pre", transform: (code, id) => (id.includes("chromium-launch") ? code.replace('channel: "chromium" }', 'channel: "chrome" }') : undefined) }],
  test: { include: ["🧱️elements/**/🧪️tests/**/🟦️.ts", "🧱️elements/**/🧪️tests/**/🟦️.tsx", "🧪️tests/**/🟦️.ts", "🧪️tests/**/🟦️.tsx"], environment: "jsdom" },
});
