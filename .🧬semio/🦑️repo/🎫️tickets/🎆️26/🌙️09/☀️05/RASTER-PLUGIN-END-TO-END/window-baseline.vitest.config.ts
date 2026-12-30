import { readFileSync } from "node:fs";
import { defineConfig } from "vitest/config";
const baseline = readFileSync("/Users/ueli/.l/raster-bundle/🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx", "utf8");
const replaceSection = (live: string, from: string, to: string) => {
  const start = live.indexOf(from), end = live.indexOf(to, start);
  const originalStart = baseline.indexOf(from), originalEnd = baseline.indexOf(to, originalStart);
  if ([start, end, originalStart, originalEnd].some(n => n < 0)) throw new Error("Window baseline section not found");
  return live.slice(0, start) + baseline.slice(originalStart, originalEnd) + live.slice(end);
};
export default defineConfig({
  plugins: [{ name: "window-pane-pre-edit", enforce: "pre", transform(code, id) {
    if (!id.endsWith("/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx")) return;
    console.log("Window pane baseline applied to", id);
    let result = replaceSection(code, "function observeWindowPanes(", "/** 🧱️ Block space");
    result = replaceSection(result, "  }, [searchExpanded]);\n", "  if (!isVisible) return null;");
    return result.replace('import { paneFrameSyncV1 } from "./⏱️pane-sync/🟦️.ts";\n', "");
  } }],
  test: { environment: "jsdom", setupFiles: [".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/window-test-setup.ts"], include: ["**/🪟️Window/🧪️tests/🧩️component/🟦️.tsx"], exclude: ["**/.cache/**", "**/node_modules/**"] },
});
