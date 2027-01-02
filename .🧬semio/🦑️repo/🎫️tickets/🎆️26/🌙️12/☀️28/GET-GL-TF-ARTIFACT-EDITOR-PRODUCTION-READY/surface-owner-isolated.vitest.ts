import { defineConfig } from "vitest/config";
export default defineConfig({
  plugins: [{
    name: "unavailable-source-custody",
    resolveId(id, importer) {
      if (id === "./🛡️source-custody/🟦️.ts" && importer?.endsWith("/🔌️host-ports/🟦️.tsx")) return "\0unavailable-source-custody";
    },
    load(id) {
      if (id === "\0unavailable-source-custody") return "export function sourceDisplayPayload() { throw new Error('Surface rendering unexpectedly used native source custody'); }";
    },
  }],
  test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🪟️surface-look/🟦️.tsx"], environment: "jsdom", maxWorkers: 1, pool: "threads" } });
