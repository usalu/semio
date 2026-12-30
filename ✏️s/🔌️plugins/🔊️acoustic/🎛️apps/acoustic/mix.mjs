export function cleanMix(value, ids) {
  const valid = new Set(ids.slice(0, 8));
  const clean = (items) => [...new Set(Array.isArray(items) ? items.filter((id) => typeof id === "string" && valid.has(id)) : [])].slice(0, 8);
  return { muted: clean(value?.muted), solo: clean(value?.solo) };
}

export function activeMix(ids, value) {
  const { muted, solo } = cleanMix(value, ids);
  return ids.filter((id) => !muted.includes(id) && (!solo.length || solo.includes(id)));
}
