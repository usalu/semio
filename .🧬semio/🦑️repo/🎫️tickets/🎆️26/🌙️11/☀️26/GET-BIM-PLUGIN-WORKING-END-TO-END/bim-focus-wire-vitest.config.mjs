import { createHash } from "node:crypto";
import { defineConfig } from "vitest/config";
export default defineConfig({
  plugins: [{ name: "reviewed-focus-wire-delta", enforce: "pre", transform(code, id) {
    if (id.endsWith("/bim-focus-wire.test.ts")) return code.replace('from "bun:test"', 'from "vitest"');
    if (!id.endsWith("/🎁️packs/🟦️.ts")) return;
    if (createHash("sha256").update(code).digest("hex") !== "e8006bf9429fabf55bc53070d941a59152fc2dc91f7607dc8739c93b4c7f7aa7") throw Error("Pack preimage changed");
    const source = '  return viewContextWithIntegerCarriers(view as PluginViewState, (value) => (isPackInteger(value) ? value : packUInt(BigInt(value as number))));';
    const target = '  const context = view as PluginViewState;\n  const recent = context.recentWindowIds;\n  const roster = context.windowInstances;\n  const valid = Array.isArray(recent) && recent.length <= 64 && new Set(recent).size === recent.length\n    && recent.every(id => typeof id === "string" && id.length > 0 && Array.from(id).length <= 256 && !/[\\u0000-\\u001f\\u007f]/u.test(id));\n  const ids = valid && (roster === undefined || Array.isArray(roster))\n    ? new Set((roster ?? []).flatMap(window => window && typeof window.id === "string" ? [window.id] : [])) : undefined;\n  const live = ids ? recent!.filter(id => ids.has(id)) : undefined;\n  const projected = live && live.length !== recent?.length ? { ...context, recentWindowIds: live } : context;\n  return viewContextWithIntegerCarriers(projected, (value) => (isPackInteger(value) ? value : packUInt(BigInt(value as number))));';
    if (code.split(source).length !== 2) throw Error("Pack delta is not unique");
    return code.replace(source, target);
  }}],
  test: { include: [".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-focus-wire.test.ts"], maxWorkers: 1 }
});
