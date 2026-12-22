const expensive = new Set(["artifact_create", "artifact_open", "artifact_validate", "inference_run", "action_invoke"]);

export function requestTimeoutMs(method, params, waitForFresh = false) {
  if (method === "initialize" && waitForFresh) return 180_000;
  return method === "tools/call" && expensive.has(params.name) ? 600_000 : 75_000;
}

export function cancellationFrame(requestId) {
  return { jsonrpc: "2.0", method: "notifications/cancelled", params: { requestId, reason: "Request deadline exceeded" } };
}

export function requestParams(method, params, requestId) {
  return method === "tools/call" && expensive.has(params.name) ? { ...params, _meta: { ...params._meta, progressToken: requestId } } : params;
}

export function matchingProgress(frame, requests) {
  const p = frame.params;
  if (frame.method !== "notifications/progress" || !p || !requests.get(p.progressToken)?.progress) return undefined;
  const result = { progressToken: p.progressToken };
  if (typeof p.progress === "number" && Number.isFinite(p.progress)) result.progress = p.progress;
  if (typeof p.total === "number" && Number.isFinite(p.total)) result.total = p.total;
  if (typeof p.message === "string") result.message = p.message.slice(0, 160);
  return result;
}

/** 🛰️ Keeps ordinary discovery bounded and allows an explicit cold publication wait. */
export function catalogDiscoveryTiming(options) {
  const runSmoke = options.includes("--smoke");
  const waitForFresh = options.includes("--wait-fresh");
  return {
    runSmoke,
    delayMs: runSmoke ? (waitForFresh ? 15_000 : 3_000) : 45_000,
    waitMs: waitForFresh ? Infinity : (runSmoke ? 120_000 : 0),
  };
}


/** 🎯️ Passes an explicitly selected catalog owner to the real MCP launcher. */
export function catalogTargetArguments(catalog, options) {
  const selected = options.filter(option => option.startsWith("--catalog-target="));
  if (!selected.length) return [];
  const target = selected[0].slice("--catalog-target=".length);
  if (selected.length !== 1 || !catalog || !/^@[a-z0-9-]+\/[a-z0-9-]+:[a-z0-9-]+$/u.test(target)) throw Error("One catalog and one valid catalog target required");
  return ["--catalog-target", target];
}
