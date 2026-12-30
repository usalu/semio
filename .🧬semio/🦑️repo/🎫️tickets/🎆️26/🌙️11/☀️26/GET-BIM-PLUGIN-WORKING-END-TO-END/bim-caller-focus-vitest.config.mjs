import { createHash } from "node:crypto";
import { defineConfig } from "vitest/config";
export default defineConfig({
  plugins: [{ name: "reviewed-caller-focus-delta", enforce: "pre", transform(code, id) {
    if (id.endsWith("/bim-caller-focus.test.ts")) return code.replace('from "bun:test"', 'from "vitest"');
    if (!id.endsWith("/📨️program-invocation/🟦️.ts")) return;
    if (createHash("sha256").update(code).digest("hex") !== "4e977fca2d88cc51a7884847a2ce9b89b286773be0dba5ba85d17f3133ebbf02") throw Error("Caller context preimage changed");
    const source = '  const normalized: ResolvedPluginViewState = {\n    ...caller,';
    const target = '  const { recentWindowIds: _callerRecentWindowIds, ...callerView } = caller;\n  const normalized: ResolvedPluginViewState = {\n    ...callerView,';
    if (code.split(source).length !== 2) throw Error("Caller context delta is not unique");
    return code.replace(source, target);
  }}],
  test: { include: [".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-caller-focus.test.ts"], maxWorkers: 1 }
});
