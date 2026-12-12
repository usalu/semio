/** 🧮 Classifies the SLOW rows of a matrix run into cost classes (counts, medians, ids). Usage: node slow-classify.mjs <rundir> */
import fs from "node:fs";
const CLS = [
  ["T", /\.tree\.select-|shell\.inspection-panel/],
  ["S", /\.sel\.|util\.direct-click|util\.hover-highlight/],
  ["P", /shell\.|tree\.groups-expand|util\.option-|win\./],
  ["R", /\.res\.(step|play|space|speed|phase|readouts)/],
  ["A", /\.act\./],
  ["E", /\.edit\.|\.del\.|hist\.|gumball\.undo|res\.stability/],
  ["O", /role\./],
];
const med = a => { const s = [...a].sort((x, y) => x - y); return s.length % 2 ? s[(s.length - 1) / 2] : Math.round((s[s.length / 2 - 1] + s[s.length / 2]) / 2); };
const by = {};
for (const app of ["2d", "3d"]) for (const l of fs.readFileSync(`${process.argv[2]}/${app}/results.jsonl`, "utf8").trim().split("\n")) {
  const r = JSON.parse(l); if (r.status !== "SLOW") continue;
  const c = CLS.find(([, re]) => re.test(r.id))?.[0] ?? "?"; (by[c] ??= []).push({ app, id: r.id, ms: r.effectMs, b: r.interactiveMs });
}
for (const [c, rows] of Object.entries(by)) console.log(c, rows.length, "2d", rows.filter(r => r.app === "2d").length, "3d", rows.filter(r => r.app === "3d").length, "median", med(rows.map(r => r.ms)), "ratio-median", (med(rows.map(r => r.ms / r.b * 100)) / 100).toFixed(1), "min", Math.min(...rows.map(r => r.ms)), "max", Math.max(...rows.map(r => r.ms)), "budgets", [...new Set(rows.map(r => r.b))].join("/"), c === "?" ? rows.map(r => r.id).join(",") : "");
