import { resolve } from "node:path";
import { defineConfig } from "vite";

export default defineConfig(({ mode }) => ({
  define: { "process.env.NODE_ENV": JSON.stringify("production") },
  plugins: mode === "baseline" ? [{
    name: "draw-bottom-dock-baseline",
    enforce: "pre",
    transform(source, id) {
      if (id !== resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🟦️.tsx")) return;
      const start = source.indexOf("    const boxes = chromePanels.map((panel) => panel.box);");
      const end = source.indexOf("  }, [isVisible, chromePanels, fill]);", start);
      if (start < 0 || end < 0) throw new Error("The authored bottom dock observer changed");
      return source.slice(0, start) + `
    const boxes = chromePanels.map((panel) => panel.box);
    const sync = () => setBottomDockPx(windowBottomDockReservePx(body.getBoundingClientRect(), boxes));
    sync();
    const observer = new ResizeObserver(sync);
    observer.observe(body);
    return () => observer.disconnect();
` + source.slice(end);
    },
  }] : [],
  build: { lib: { entry: resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-resize-browser-entry-jan01.ts"), formats: ["es"], fileName: () => "window.js" } },
}));
