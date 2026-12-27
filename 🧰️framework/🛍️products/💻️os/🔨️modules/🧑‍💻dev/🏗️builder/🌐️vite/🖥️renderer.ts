import path from "node:path";
import entries from "../../🖥️renderer/🔣️entries.json" with { type: "json" };

/** 🖥️ Selects the single renderer boot adapter for this Vite build. */
export function activeRendererPathV1(root: string, renderer: string): string {
  return path.resolve(root, renderer === "wgpu" ? entries.wgpu : entries.react);
}
