import { defineConfig } from "vitest/config";
export default defineConfig({
  plugins: process.env.CLIPBOARD_KEYS_RED === "1" ? [{ name: "clipboard-keys-red", enforce: "pre", transform(code, id) { if (!id.includes("🔤️text-editor/🟦️.tsx")) return; const from = "onKeyDown={event => {\n        event.stopPropagation();"; if (!code.includes(from)) throw new Error("text keyboard handler not found"); return code.replace(from, `${from}\n        event.preventDefault();`); } }] : [],
  test: { environment: "jsdom", include: ["**/🔤️text-editor/🧪️tests/📋️clipboard-keys/🟦️.tsx"] },
});
