/** 🆚 Before/after comparison of two matrix runs per cost class and per row. Usage: node fx-compare.mjs <beforeDir> <afterDir> (each holds 2d/results.jsonl and 3d/results.jsonl). The class set is the one of slow-classify.mjs; rows are the baseline's SLOW rows plus every row that is SLOW in the new run. */
import fs from "node:fs";
const CLS = [["T tree-row selection", /\.tree\.select-|shell\.inspection-panel/], ["S canvas selection", /\.sel\.|util\.direct-click|util\.hover-highlight/], ["P pure-UI opens", /shell\.|tree\.groups-expand|util\.option-|win\./], ["R results playback", /\.res\.(step|play|space|speed|phase|readouts)/], ["A palette actions", /\.act\./], ["E edits/delete/history/undo", /\.edit\.|\.del\.|hist\.|gumball\.undo|res\.stability/], ["O role switch", /role\./]];
const load = d => { const m = new Map(); for (const app of ["2d", "3d"]) { const f = `${d}/${app}/results.jsonl`; if (!fs.existsSync(f)) continue; for (const l of fs.readFileSync(f, "utf8").trim().split("\n")) { const r = JSON.parse(l); m.set(r.id, r); } } return m; };
const med = a => { if (!a.length) return "-"; const s = [...a].sort((x, y) => x - y); return s.length % 2 ? s[(s.length - 1) / 2] : Math.round((s[s.length / 2 - 1] + s[s.length / 2]) / 2); };
const before = load(process.argv[2]), after = load(process.argv[3]);
const ids = [...before.values()].filter(r => r.status === "SLOW").map(r => r.id);
for (const r of after.values()) if (r.status === "SLOW" && !ids.includes(r.id)) ids.push(r.id);
const cls = id => CLS.find(([, re]) => re.test(id))?.[0] ?? "? other";
const fmt = r => (r ? `${r.status} ${r.effectMs ?? "-"}` : "-");
const out = [];
out.push("| class | rows | SLOW before | SLOW after | PASS after | FAIL after | median ms before | median ms after |", "| --- | --- | --- | --- | --- | --- | --- | --- |");
const groups = {}; for (const id of ids) (groups[cls(id)] ??= []).push(id);
for (const [c, list] of Object.entries(groups).sort()) {
  const b = list.map(i => before.get(i)).filter(Boolean), a = list.map(i => after.get(i)).filter(Boolean);
  out.push(`| ${c} | ${list.length} | ${b.filter(r => r.status === "SLOW").length} | ${a.filter(r => r.status === "SLOW").length} | ${a.filter(r => r.status === "PASS").length} | ${a.filter(r => r.status === "FAIL").length} | ${med(b.map(r => r.effectMs).filter(v => v != null))} | ${med(a.map(r => r.effectMs).filter(v => v != null))} |`);
}
out.push("", "| row | budget | before | after | gating step after | probe |", "| --- | --- | --- | --- | --- | --- |");
for (const id of ids.sort((x, y) => cls(x).localeCompare(cls(y)) || x.localeCompare(y))) { const b = before.get(id), a = after.get(id); out.push(`| ${id} | ${(a ?? b)?.interactiveMs ?? "-"} | ${fmt(b)} | ${fmt(a)} | ${a?.effectStep ?? ""} | ${/harness clock/.test(a?.effectStep ?? "") ? "harness fallback" : a?.effectMs != null ? "page clock" : "-"} |`); }
const tally = m => { const t = {}; for (const r of m.values()) t[r.status] = (t[r.status] ?? 0) + 1; return JSON.stringify(t); };
out.push("", `Totals before ${tally(before)}; after ${tally(after)}.`);
console.log(out.join("\n"));
