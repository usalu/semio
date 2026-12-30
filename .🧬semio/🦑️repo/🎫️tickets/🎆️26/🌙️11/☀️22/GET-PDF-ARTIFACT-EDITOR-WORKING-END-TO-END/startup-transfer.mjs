/** 🏷️ Classifies static URL queries without retaining their values. */
export function transferQueryKind(search) {
  if (!search) return "none";
  if (/^\?h=[a-f0-9]{32}$/u.test(search)) return "component";
  if (/^\?v=[a-zA-Z0-9_.-]+$/u.test(search)) return "version";
  return "other";
}

/** 🧷️ Compares public request identities inside one observer without publishing query values. */
export function createTransferRequestGroups() {
  const identities = new Map();
  return {
    identify(path, method, search) {
      if (search && !/^\?(?:h=[a-f0-9]{32}|v=[A-Za-z0-9_.-]{1,128})$/u.test(search)) return null;
      const key = JSON.stringify([method, path, search]);
      const prior = identities.get(key);
      if (prior !== undefined) return prior;
      const group = identities.size + 1;
      identities.set(key, group);
      return group;
    },
    clear() { identities.clear(); },
  };
}

/** 📊️ Aggregates completed direct browser transfers, preserving duplicate fetch counts. */
export function summarizeTransfer(rows) {
  const totals = { complete: 0, pending: 0, failed: 0, redirected: 0, cached: 0, fetched: 0, wireBytes: 0, pageWireBytes: 0, workerWireBytes: 0, errorResponses: 0 };
  const assets = new Map();
  for (const { path, target, status, wireBytes, cached, done } of rows) {
    totals[done]++;
    if (done !== "complete") continue;
    if (status >= 400) totals.errorResponses++;
    if (cached) { totals.cached++; continue; }
    totals.fetched++;
    totals.wireBytes += wireBytes;
    totals[target === "page" ? "pageWireBytes" : "workerWireBytes"] += wireBytes;
    const asset = assets.get(path) ?? [path, 0, 0];
    asset[1] += wireBytes;
    asset[2]++;
    assets.set(path, asset);
  }
  const largest = [...assets.values()].sort((first, second) => second[1] - first[1] || first[0].localeCompare(second[0])).slice(0, 16);
  return { totals, largest };
}
