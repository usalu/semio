import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {defineConfig} from "vitest/config";
const system=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts");
const compact=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts");
const shared = process.env.RASTER_STAGED_SHARED_CLIPBOARD === "1" ? new Map((await Bun.file(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/compact-png-shared-carrier-inputs.json")).json()).map(row=>[resolve(row.path),resolve(row.staged)])) : new Map();
export default defineConfig({ plugins: [{ name: "staged-raster-system-clipboard", enforce: "pre", load(id) {
  if(process.env.RASTER_STAGED_CLIPBOARD==="1" && id===system)return readFile(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/system-png-clipboard-activation.ts"),"utf8");
  if(process.env.RASTER_STAGED_COMPACT_CLIPBOARD==="1" && id===compact)return readFile(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/compact-png-invocation-frames.ts"),"utf8");
  const next=shared.get(id);
  return typeof next==="string" ? readFile(next,"utf8") : null;
} }], test: { environment: "jsdom", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪪️window-action-panel/🟦️.ts"], fileParallelism: false } });
