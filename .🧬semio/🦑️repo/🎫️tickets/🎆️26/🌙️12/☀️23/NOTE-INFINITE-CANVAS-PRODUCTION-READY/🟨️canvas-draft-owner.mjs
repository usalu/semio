const prefix = "semio.canvas-draft.v1:";
const limit = 65536;
const sorted = value => Array.isArray(value) ? value.map(sorted) : value && typeof value === "object" ? Object.fromEntries(Object.keys(value).sort().map(key => [key, sorted(value[key])])) : value;
export const canonical = value => JSON.stringify(sorted(value));
export const key = record => prefix + JSON.stringify([record.hostDocument, record.plugin, record.app, record.canvas, record.block, record.owner]);
export function write(storage, record, validate) {
  try { const raw = canonical(record); if (!validate(record) || record.base.kind !== record.draft.kind || raw.length > limit) return false; storage.setItem(key(record), raw); return true; } catch { return false; }
}
export function read(storage, address, validate) {
  try { const raw = storage.getItem(key(address)); if (raw === null || raw.length > limit) return null; const record = JSON.parse(raw); return validate(record) && record.base.kind === record.draft.kind && key(record) === key(address) && canonical(record) === raw ? record : null; } catch { return null; }
}
export function outcome(record, address, published, authorLive) {
  if (["hostDocument", "plugin", "app", "canvas", "block"].some(field => record[field] !== address[field]) || record.draft.kind !== published.kind) return "foreign";
  if (authorLive) return "blocked";
  if (canonical(record.draft) === canonical(published)) return "settled";
  return canonical(record.base) === canonical(published) ? "offer" : "conflict";
}
export async function retireExact(storage, locks, record, published, validate, acknowledgement) {
  try { return await locks(record.owner, async held => { if (!held || !acknowledgement || acknowledgement.owner !== record.owner || acknowledgement.revision !== record.revision) return false; const current = read(storage, record, validate); if (!current || canonical(current) !== canonical(record) || canonical(published()) !== canonical(record.draft)) return false; storage.removeItem(key(record)); return true; }); } catch { return false; }
}
