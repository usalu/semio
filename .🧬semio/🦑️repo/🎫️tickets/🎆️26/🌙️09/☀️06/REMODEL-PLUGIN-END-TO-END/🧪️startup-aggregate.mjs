/** ⏱️ Summarizes observed core-part responses without inventing missing bytes or times. */
export function aggregateCoreResponses(rows, parts, originMs) {
  const paths = new Set(parts.map(part => new URL(part.path.split("/").map(encodeURIComponent).join("/"), "http://example.test/").pathname));
  return aggregateResponses(rows.filter(row => paths.has(new URL(row.url).pathname)), originMs);
}

/** 🪟️ Summarizes the first-party Vite shell scripts separately from plugin and third-party code. */
export function aggregateShellScripts(rows, siteOrigin, originMs) {
  return aggregateResponses(rows.filter(row => {
    const url = new URL(row.url);
    return url.origin === siteOrigin && row.type === "script" && /^\/assets\/[^/]+\.m?js$/u.test(url.pathname);
  }), originMs);
}

function aggregateResponses(selected, originMs) {
  const started = selected.filter(row => Number.isFinite(row.startTime) && row.startTime >= 0);
  const timed = started.map(row => row.startTime - originMs);
  const completed = started.filter(row => Number.isFinite(row.responseEnd) && row.responseEnd >= 0)
    .map(row => row.startTime - originMs + row.responseEnd);
  return {
    requests: selected.length,
    observedBodyBytes: selected.reduce((sum, row) => sum + (Number.isFinite(row.responseBodySize) ? row.responseBodySize : 0), 0),
    unknownBodySizes: selected.filter(row => !Number.isFinite(row.responseBodySize)).length,
    firstRequestMs: timed.length ? Math.min(...timed) : null,
    lastResponseMs: completed.length ? Math.max(...completed) : null,
    responses: selected,
  };
}

/** ⏳ Keeps response metadata sampling from delaying the measured navigation indefinitely. */
export async function settleResponseSamples(requests, timeoutMs) {
  let timer;
  try {
    return await Promise.race([
      Promise.allSettled(requests).then(() => true),
      new Promise(resolve => { timer = setTimeout(() => resolve(false), timeoutMs); }),
    ]);
  } finally {
    clearTimeout(timer);
  }
}
