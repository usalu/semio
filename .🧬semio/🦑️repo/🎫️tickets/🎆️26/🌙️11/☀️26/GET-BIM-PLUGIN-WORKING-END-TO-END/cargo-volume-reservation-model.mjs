export function decide(volumes, requests) {
  const held = new Map(), accepted = [];
  for (const { id, needs } of requests) {
    if (Object.entries(needs).every(([volume, need]) => {
      const row = volumes[volume];
      return row && Number.isSafeInteger(row.free) && Number.isSafeInteger(row.floor) && Number.isSafeInteger(need) && need >= 0 && row.free - row.floor - (held.get(volume) ?? 0) >= need;
    })) {
      accepted.push(id);
      for (const [volume, need] of Object.entries(needs)) held.set(volume, (held.get(volume) ?? 0) + need);
    }
  }
  return accepted;
}
