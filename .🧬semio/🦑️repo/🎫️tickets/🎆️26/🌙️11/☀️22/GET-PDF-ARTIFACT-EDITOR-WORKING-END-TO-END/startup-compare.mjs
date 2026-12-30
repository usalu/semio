import { readStaticCoreProof } from './static-core-proof.mjs';

/** 🧭 Checks each cold checkpoint against the exact proof paths and successful worker responses. */
export function measure(journey, proof) {
  const parsed = readStaticCoreProof(proof);
  if (!Array.isArray(journey) || journey.length !== 1 || journey[0].pass !== true || journey[0].step !== 'Cold startup and first PDF open recorded') throw Error('Cold journey did not pass');
  const e = journey[0].evidence;
  if (!e || !Array.isArray(e.faults) || e.faults.length || !Number.isFinite(e.bootMs) || !Number.isFinite(e.openedMs) || e.bootMs < 0 || e.openedMs < e.bootMs) throw Error('Invalid timings or faults');
  const paths = [...parsed.sizes.keys()].map(name => parsed.directory + '/' + name);
  for (const stage of [e.boot, e.opened]) {
    if (!stage || !Array.isArray(stage.routes) || stage.dropped !== 0 || !Array.isArray(stage.errors) || stage.errors.length || !(stage.workerLanes > 0) || !Number.isSafeInteger(stage.totals?.wireBytes) || stage.totals.wireBytes <= 0 || stage.totals.workerWireBytes <= 0 || stage.totals.failed || stage.totals.errorResponses) throw Error('Incomplete transfer checkpoint');
    const matching = stage.routes.filter(row => { try { return paths.includes(decodeURIComponent(row.path)); } catch { return false; } });
    for (const path of paths) {
      const rows = matching.filter(row => decodeURIComponent(row.path) === path);
      if (!rows.length || rows.some(row => row.target !== 'worker' || row.done !== 'complete' || row.status !== 200 || row.cached !== false || (row.method !== undefined && row.method !== 'GET'))) throw Error('Missing or unsuccessful core worker response: ' + path);
    }
  }
  return { bootMs: e.bootMs, openedMs: e.openedMs, bootBytes: e.boot.totals.wireBytes, openedBytes: e.opened.totals.wireBytes };
}

/** 📊 Reports raw deltas without asserting a performance threshold. */
export function compare(candidate, baseline) {
  return Object.fromEntries(Object.keys(baseline).map(key => [key, { baseline: baseline[key], candidate: candidate[key], delta: candidate[key] - baseline[key] }]));
}
