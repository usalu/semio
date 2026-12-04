/** 🛡️ Keeps diagnostic selectors out of a canonical launch. */
export function launchEnvironment(parent) {
  const excluded = new Set(["SEMIO_PLUGIN_CATALOG", "SEMIO_DEV_SERVE_INSTANCE_ROOT", "SEMIO_PLAYGROUND_SESSION_OUTPUT_ROOT", "SEMIO_RUNTIME_DIAGNOSTICS", "SEMIO_WORKSPACE_ROOT_PATH", "SEMIO_WGPU_COMPOSITION_PATH", "S_OS_PORT", "S_DATA_DIR", "S_HUB_URL", "S_LOCAL_ONLY"]);
  return Object.fromEntries(Object.entries(parent).filter(([key]) => !key.startsWith("SEMIO_PROBE_") && !excluded.has(key)));
}

/** 🌳️ Accepts only the sole listener inside the pinned live launch ancestry. */
export function ownedListener(pids, chain, root, currentRoot, listener, after) {
  if (pids.length !== 1 || !listener || pids[0] !== listener.pid || !currentRoot ||
      currentRoot.pid !== root.pid || currentRoot.startMs !== root.startMs || listener.startMs < after - 1000 ||
      !chain.some(row => row.pid === root.pid)) throw Error("Listener is not owned by the fresh canonical launch");
  return listener.pid;
}
