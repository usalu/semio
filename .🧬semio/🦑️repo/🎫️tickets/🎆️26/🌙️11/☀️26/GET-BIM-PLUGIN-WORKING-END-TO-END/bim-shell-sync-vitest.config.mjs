import { defineConfig } from "vitest/config";
import { transformShellSyncV1 } from "./bim-shell-sync-transform.mjs";
export default defineConfig({ plugins: [{ name: "reviewed-shell-sync", enforce: "pre", transform: (code, id) => transformShellSyncV1(code, id) }], test: { include: [".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-shell-sync-store.test.tsx"], environment: "jsdom", maxWorkers: 1 } });
