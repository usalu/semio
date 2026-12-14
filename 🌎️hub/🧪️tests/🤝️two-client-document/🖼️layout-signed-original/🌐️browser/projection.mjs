/** 🔁️ Observes a fresh asynchronous renderer projection until its required condition is true. */
export async function waitForProjection(label, read, accept, { now = Date.now, pause, timeout = 15000, interval = 50 } = {}) {
  const until = now() + timeout;
  let observed;
  while (now() < until) {
    observed = await read();
    if (await accept(observed)) return observed;
    await pause(interval);
  }
  throw Error(label + " projection timed out: " + JSON.stringify(observed));
}

/** 🔢 Reads one visible numeric control from the published renderer roster. */
export function publishedNumberAt(snapshot, windowId, key) {
  const surfaces = (snapshot?.windows ?? []).filter(surface => surface.windowId === windowId);
  if (surfaces.length !== 1) return null;
  const nodes = surfaces[0].nodes.filter(node => node.key === key && node.hidden !== true);
  return nodes.length === 1 && Number.isFinite(nodes[0].valueNow) ? nodes[0].valueNow : null;
}

/** 🧾 Reads the submitted numeric arguments for one Layout Inspector field. */
export function submittedNumericActions(rows, { after, controllerId, action, field }) {
  return rows.flatMap(row => {
    if (row.seq <= after || row.action !== action || row.controllerId !== controllerId || typeof row.args !== "string") return [];
    let args;
    try { args = JSON.parse(row.args); } catch { return []; }
    if (args?.field !== field) return [];
    const value = Number.isFinite(args.value) || typeof args.value === "string" ? args.value : null;
    return [{ seq: row.seq, pageId: args.pageId ?? args.id ?? null, value }];
  });
}
