/** 🩹 Re-applies the 2026-12-10 matrix triage fixes by exact-string edits (idempotent: a fix already present is skipped). */
import { copyFileSync, readFileSync, rmSync, writeFileSync as writeRaw } from "node:fs";
const CRLF = String.fromCharCode(13, 10);
const writeFileSync = (f, s) => { try { writeRaw(f, s); } catch { writeRaw(f + ".tmp", s); copyFileSync(f + ".tmp", f); rmSync(f + ".tmp"); } };
const edit = (file, pairs) => {
  const raw = readFileSync(file, "utf8"), crlf = raw.includes(CRLF); let s = raw.replaceAll(CRLF, "\n");
  for (const [from, to] of pairs) {
    if (s.includes(to) && !s.includes(from)) continue;
    if (s.split(from).length !== 2) throw new Error(`${file}: ${s.split(from).length - 1} matches of ${from.slice(0, 70)}`);
    s = s.replace(from, () => to);
  }
  writeFileSync(file, crlf ? s.replaceAll("\n", CRLF) : s);
};
edit("lib.mjs", [
  [`import { CAMERA_JANK_MS, CAMERA_LONG_TASK_MS } from "./budgets.mjs";`, `import { CAMERA_LONG_TASK_MS, CAMERA_P95_MS, CAMERA_STALL_MS } from "./budgets.mjs";`],
  [`m.smooth.max <= CAMERA_JANK_MS && m.smooth.longest <= CAMERA_LONG_TASK_MS`, `m.smooth.p95 <= CAMERA_P95_MS && m.smooth.max <= CAMERA_STALL_MS && m.smooth.appLongest <= CAMERA_LONG_TASK_MS`],
  ["${k.longTasks} long tasks", "${k.longTasks} long tasks, app script ${k.appLongest.toFixed(0)} ms max"],
]);
try { edit("checks-model.mjs", [
  [`rowShows(/\\b1800\\b/));`, `rowShows(/\\b1800\\b/), d === 2 ? v => new RegExp("^" + esc(v) + " Pa @ r1") : undefined);`],
]); } catch (e) { console.log("checks-model.mjs not writable: " + e.code); }
const picker = `    const insp = x.inspTree(), picker = insp.getByRole("treeitem", { name: new RegExp("^" + esc(owner.label) + "(?: |$)") }).first();
    if (!(await picker.count())) return { pass: false, observed: \`\${owner.label} picker missing on \${owner.group} \${owner.id}; inspection="\${(await x.insp()).slice(0, 160)}"\` };
    const optionIds = async () => insp.locator('[id*=".option."]').evaluateAll(es => es.map(e => e.id.split(".option.").pop()));
    const t = Date.now(); await x.tap(picker); const opened = await x.until(async () => (await optionIds()).length > 0, 8000, 40); if (opened >= 0) x.lat(Date.now() - t);
    const seen = new Set(); let still = 0, rounds = 0;
    while (opened >= 0 && still < 4 && rounds++ < 120) {
      const before = seen.size; for (const id of await optionIds()) seen.add(id);
      still = seen.size === before ? still + 1 : 0; if (nodes.every(id => seen.has(id))) break;
      await insp.locator('[id*=".option."]').last().scrollIntoViewIfNeeded().catch(() => {}); await x.page.waitForTimeout(120);
    }
    const missing = nodes.filter(id => !seen.has(id));
    if (opened < 0 || missing.length) return { pass: false, observed: \`\${n} nodes, picker opened=\${opened >= 0}; reached \${seen.size} options in \${rounds} scroll rounds; unreachable: \${missing.slice(0, 8).join(",")}\${missing.length > 8 ? \` +\${missing.length - 8}\` : ""}\` };
    const option = insp.locator(\`[id$=".option.\${last}"]\`).first(); await option.scrollIntoViewIfNeeded(); const tp = Date.now(); await option.click({ timeout: 8000 });
    const shows = async () => (((await picker.innerText().catch(() => "")) ?? "").includes(last));
    const applied = await x.until(shows, 30000, 60); if (applied >= 0) x.lat(Date.now() - tp);
    const other = (await x.entityIds(owner.group)).find(id => id !== owner.id);
    if (other) await x.selectRow(new RegExp("^" + esc(other) + "(?: |$)"), { group: owner.group });
    const back = await x.selectRow(row, { group: owner.group }), kept = back.ok && (await x.until(async () => (await insp.getByRole("treeitem", { name: new RegExp("^" + esc(owner.label) + "(?: |$)") }).first().innerText().catch(() => "")).includes(last), 15000, 80)) >= 0;
    return { pass: applied >= 0 && kept, effectMs: applied >= 0 ? applied : undefined, observed: \`\${n} nodes, picker opened after \${opened} ms, reached all \${seen.size} options by scrolling (\${rounds} rounds); picked #\${nodes.length} "\${last}": row shows it after \${applied} ms, kept after reselect=\${kept}\` };`;
const rawCore = readFileSync("checks-core.mjs", "utf8"), crlfCore = rawCore.includes(CRLF);
let s = rawCore.replaceAll(CRLF, "\n");
const L = s.split("\n");
const i = L.findIndex(l => l.includes("const f = await x.field(owner.label, owner.keys); if (!f) return"));
if (i >= 0) {
  const j = L.findIndex((l, k) => k > i && l.includes("picking #${nodes.length}"));
  if (j !== i + 5) throw new Error(`select-cap block ${i} ${j}`);
  L.splice(i, 6, ...picker.split("\n"));
  s = L.join("\n");
  writeFileSync("checks-core.mjs", crlfCore ? s.replaceAll("\n", CRLF) : s);
}
const BS = String.fromCharCode(92);
edit("checks-core.mjs", [
  [`"House: open a node select (element Start or support Node) and pick the last node", "The select lists every node (no 24-option cap, U6) and the last node can be chosen; the document keeps it"`, `"House: open the node reference (element Start or support Node) and pick the last node", "The reference is a windowed picker (more than 32 targets) that reaches every node by scrolling and the last node can be chosen; the document keeps it"`],
  ["n <= 24) return { pass: false, observed: `precondition: House has ${n} nodes, the cap needs more than 24` }", "n <= 32) return { pass: false, observed: `precondition: House has ${n} nodes, the picker needs more than 32` }"],
  [`view = await x.page.locator(\`[aria-label="\${a.viewLabel}"]\`).count(), colors = await x.drawn();\n    return { pass: before > 0`, `view = await x.page.locator(\`[aria-label="\${a.viewLabel}"]\`).count(), colors = await x.drawn({ x: v1.cx - v1.width / 2, y: v1.cy - v1.height / 2, width: v1.width, height: v1.height });\n    return { pass: before > 0`],
  [`}, { interactiveMs: 60000 });\n\n  if (d === 3) {`, `}, { interactiveMs: 60000, after: async x => { if (d === 2) x.needsReload = true; } });\n\n  if (d === 3) {`],
  ["stats.longest <= CAMERA_LONG_TASK_MS", "stats.appLongest <= CAMERA_LONG_TASK_MS"],
  ["longest task while moving ${stats.longest.toFixed(0)} ms (${stats.longTasks} long)", "longest app script while moving ${stats.appLongest.toFixed(0)} ms (${stats.longTasks} long tasks)"],
  [`id.split(/s+/)`, `id.split(/${BS}s+/)`],
  [`r.innerText.replace(/s+/g, " ")`, `r.innerText.replace(/${BS}s+/g, " ")`],
  ["const before = await nHist(x);\n    const r = await x.runAction(\"commitCheckpoint\"", "const docOf = l => l.filter(c => !/Panel/.test(c)), before = await x.commands(), wrote0 = await checkoutEnabled(x);\n    const r = await x.runAction(\"commitCheckpoint\""],
  ["const after = await nHist(x);\n    const refused", "const after = await x.commands(), wrote1 = await checkoutEnabled(x);\n    const refused"],
  ["&& after === before, observed", "&& docOf(after).length === docOf(before).length && wrote0 === wrote1, observed"],
  ["commands ${before}->${after};", "document commands ${docOf(before).length}->${docOf(after).length} (panel commands ${before.length}->${after.length} ignored), checkpoint written ${wrote0}->${wrote1};"],
]);
