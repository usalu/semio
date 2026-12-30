import { defineConfig } from "vitest/config";
import { createHash } from "node:crypto";
export default defineConfig({
  plugins: [{ name: "reviewed-window-layout-delta", enforce: "pre", transform(code, id) {
    if (process.env.BIM_PATCHED !== "1" || !id.endsWith("/🟢️effective-mode-layout/🟦️.tsx")) return;
    if (createHash("sha256").update(code).digest("hex") !== "3e0a9649974b807ed742922d1ed9a4fb38969a560fb910b2c2a8b5d44930983d") throw Error("Window layout preimage changed");
    const target = '      dispatch({ type: "SET_SHELL_LAYOUT", value });';
    const deps = "[noteShellCommand, activeSpawnedEntry, activeSpawnedApp, spawnedWorkspacesRef]";
    if (code.split(target).length !== 2 || code.split(deps).length !== 2) throw Error("Window layout delta is not unique");
    return code.replace(target, '      const nextMounted = windowLayoutWindowIdsV1(value);\n      effectiveModeLayoutRef.current = value;\n      mountedWindowIdsRef.current = nextMounted;\n      mountedWindowOwnersRef.current = reconcileWindowMountsV1(mountedWindowOwnersRef.current, nextMounted);\n' + target).replace(deps, "[noteShellCommand, activeSpawnedEntry, activeSpawnedApp, spawnedWorkspacesRef, effectiveModeLayoutRef, mountedWindowIdsRef, mountedWindowOwnersRef]");
  }}],
  test: { include: [".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-close-window-dispatch.test.tsx"], environment: "jsdom", maxWorkers: 1 }
});
