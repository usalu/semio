/** 📦️ Ticket-only version owner; asset bytes stand for independently verified exact responses. */
export function releaseOwner() {
  const releases = new Map(), pins = new Map();
  let current = null, candidate = null;
  return {
    begin(id, assets) {
      if (candidate || releases.has(id) || !id || !assets.length || new Set(assets.map(x => x.url)).size !== assets.length) return false;
      candidate = { id, assets: new Map(assets.map(x => [x.url, { expected: x.digest, actual: null }])) };
      return true;
    },
    receive(url, digest) {
      const item = candidate?.assets.get(url);
      if (!item || item.actual !== null || digest !== item.expected) return false;
      item.actual = digest; return true;
    },
    commit() {
      if (!candidate || [...candidate.assets.values()].some(x => x.actual !== x.expected)) return false;
      releases.set(candidate.id, candidate.assets); current = candidate.id; candidate = null; return true;
    },
    cancel() { if (!candidate) return false; candidate = null; return true; },
    navigate(client, previous, update, safe) {
      const old = previous === null ? null : pins.get(previous);
      if (previous !== null && !old) return false;
      if (update && !safe) return false;
      const id = update ? current : (old ?? current);
      if (!id || !releases.has(id) || [...releases.get(id).values()].some(x => x.actual !== x.expected)) return false;
      pins.set(client, id);
      return true;
    },
    asset(client, url) {
      const id = pins.get(client), assets = releases.get(id), value = assets?.get(url);
      if (!value || value.actual !== value.expected || [...assets.values()].some(x => x.actual !== x.expected)) return null;
      return `${id}:${value.actual}`;
    },
    restart() { return true; },
    close(client) { return pins.delete(client); },
    evict(id) { if (id === current || [...pins.values()].includes(id)) return false; return releases.delete(id); },
    lose(id, url) { const item = releases.get(id)?.get(url); if (!item) return false; item.actual = null; return true; },
    state() { return { current, candidate: candidate?.id ?? null, pins: Object.fromEntries([...pins].sort()), releases: [...releases.keys()].sort() }; }
  };
}
