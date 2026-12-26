export function parts(buffer) {
  const o = JSON.parse(buffer.toString());
  const map = new Map([...o.layers.map(l => [l.id, "layer:" + l.name]), ...o.nodes.map(n => [n.id, "node:" + n.label])]);
  const clean = v => Array.isArray(v) ? v.map(clean) : v && typeof v === "object" ? Object.fromEntries(Object.entries(v).filter(([k]) => !["id", "childId"].includes(k)).map(([k, x]) => [k, clean(x)])) : typeof v === "string" ? map.get(v) ?? v : v;
  const out = {};
  for (const m of o.models) out["objects " + m.id] = m.semioModel.elements.map(e => JSON.stringify(clean(e)));
  for (const key of ["layers", "nodes", "annotations", "constructionPlanes", "breps", "drawings"]) out[key] = o[key].map(x => JSON.stringify(clean(x)));
  out.references = Object.entries(o.references).flatMap(([k, rows]) => rows.map(r => k + " " + JSON.stringify(clean(r))));
  return out;
}
export const minus = (a, b) => { const rest = [...b]; return a.filter(x => { const i = rest.indexOf(x); if (i < 0) return true; rest.splice(i, 1); return false; }); };
/** What `after` holds beyond `before`, compared with `source`, per section. */
export function compare(source, before, after) {
  const s = parts(source), b = parts(before), a = parts(after), lines = [];
  for (const key of Object.keys(s)) {
    const added = minus(a[key] ?? [], b[key] ?? []), lost = minus(b[key] ?? [], a[key] ?? []), absent = minus(s[key], a[key] ?? []), extra = minus(added, s[key]);
    if (s[key].length + added.length + lost.length === 0) continue;
    lines.push(`${key}: source ${s[key].length}, added ${added.length}, source rows not found ${absent.length}, added rows unlike the source ${extra.length}, earlier rows changed ${lost.length}${extra.length ? "\n      added: " + extra[0].slice(0, 900) : ""}${absent.length ? "\n      wanted: " + absent[0].slice(0, 900) : ""}`);
  }
  return lines.join("\n");
}
