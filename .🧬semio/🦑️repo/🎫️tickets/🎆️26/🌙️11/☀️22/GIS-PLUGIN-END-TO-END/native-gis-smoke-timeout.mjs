const expensive = new Set(["artifact_create", "artifact_open", "artifact_validate", "inference_run"]);

export function requestTimeoutMs(method, params) {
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
