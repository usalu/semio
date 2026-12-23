const { R, Z, make, layersOf, fs, path } = require("./lib.cjs");
const { walk, BROWSER, SERVE } = require("./walk.cjs");
const { execFileSync, spawnSync } = require("child_process");
const STAGE = `${Z}/integration-7`, OUT = `${Z}/browser-7/tree`, HAND = `${Z}/browser7-tools/hand`;
const journal = JSON.parse(fs.readFileSync("journal.json"));
const KEYS = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️gesture-keys/🟦️.ts";
const FOUND = `${R}/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/🗑️generated/missing-modules/found/gesture-keys.ts`;
const EXTERNAL = /^(@semio-tech\/(framework-surface-rs|flow-core|framework-editor-rs)|.*renderer-modules\/wgpu\/|.*🎞️frame-worker\.js\/)/;
const STALE_GENERATED = /^(DockSkeleton|DockTab|PersistedAnchor|DockState|SpawnedWorkspaceStoreV1|CapabilityText)$/;
const read = p => (fs.existsSync(p) ? fs.readFileSync(p, "utf8") : undefined);
const tests = [];
(function list(d) { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const p = `${d}/${e.name}`; if (e.isDirectory()) list(p); else if (/\.tsx?$/.test(p)) tests.push(p.slice(`${STAGE}/tree/`.length)); } })(`${STAGE}/tree`);
const ROOTS = [...BROWSER, ...SERVE, ...tests];
const chosen = fs.existsSync("chosen.json") && !process.argv.includes("--fresh") ? JSON.parse(fs.readFileSync("chosen.json")) : {};
if (!Object.keys(chosen).length) { fs.rmSync(`${Z}/browser-7`, { recursive: true, force: true }); execFileSync("cp", ["-Rc", STAGE, `${Z}/browser-7`]); fs.mkdirSync(path.dirname(`${OUT}/${KEYS}`), { recursive: true }); if (!fs.existsSync(`${R}/${KEYS}`)) fs.copyFileSync(FOUND, `${OUT}/${KEYS}`); }
const headCache = new Map();
function head(rel) { if (!headCache.has(rel)) { const r = spawnSync("git", ["-C", R, "show", `HEAD:${rel}`], { env: { ...process.env, GIT_OPTIONAL_LOCKS: "0" }, encoding: "utf8", maxBuffer: 1 << 26 }); headCache.set(rel, r.status === 0 ? r.stdout : undefined); } return headCache.get(rel); }
function versions(rel) {
  const live = read(`${R}/${rel}`), seen = new Set([live]), out = [];
  for (const [t, origin, sha] of journal[rel] ?? []) { const text = read(`/Volumes/semio-store/v1/blobs/${sha.slice(0, 2)}/${sha}`); if (text !== undefined && !seen.has(text)) { seen.add(text); out.push({ text, at: t, label: `store ${new Date(t).toTimeString().slice(0, 5)} ${origin} ${sha.slice(0, 12)}` }); } }
  const h = head(rel);
  if (h !== undefined && !seen.has(h)) out.push({ text: h, at: 0, label: "HEAD a654c062 (16:01)" });
  return out;
}
function overlaid(rel, text) {
  const mine = read(`${STAGE}/tree/${rel}`);
  if (mine === undefined) return { text, how: "older" };
  if (fs.existsSync(`${HAND}/${rel}`)) return { text: read(`${HAND}/${rel}`), how: "hand merge", fixed: true };
  const base = read(`${STAGE}/base/${rel}`);
  if (base === undefined) return null;
  const dir = fs.mkdtempSync(`${Z}/browser7-tools/m-`);
  for (const [n, c] of [["older", text], ["base", base], ["mine", mine]]) fs.writeFileSync(`${dir}/${n}`, c);
  const r = spawnSync("git", ["merge-file", "-p", `${dir}/older`, `${dir}/base`, `${dir}/mine`], { encoding: "utf8", maxBuffer: 1 << 26 });
  fs.rmSync(dir, { recursive: true });
  return r.status === 0 ? { text: r.stdout, how: "our change on older" } : null;
}
function score(w, rel, text) {
  const file = `${R}/${rel}`, info = w.parse(file, text), bad = [];
  for (const i of info.imports) {
    const spec = i.spec.replace(/\?.*$/, "");
    if (/^(node|bun|virtual):/.test(spec) || spec === "bun" || EXTERNAL.test(spec) || !/^(\.|@semio-tech)/.test(spec)) continue;
    let t = w.resolve(spec, file);
    if (!t && spec.startsWith(".")) { const p = path.resolve(path.dirname(file), spec); if (w.host.fileExists(p)) t = p; }
    if (!t) { bad.push(spec); continue; }
    if (i.names.length && !/\.json$/.test(t) && !i.spec.includes("?") && !t.includes("/node_modules/")) { const x = w.exportsOf(t); if (x) for (const n of i.names) if (!x.has(n) && !STALE_GENERATED.test(n)) bad.push(n); }
  }
  return bad;
}
const relevant = p => !(p.kind !== "name" && EXTERNAL.test(p.spec)) && !(p.kind === "name" && STALE_GENERATED.test(p.spec));
for (let round = 1; round <= 40; round++) {
  const layers = [OUT];
  const problems = walk(layers, ROOTS).problems.filter(relevant);
  console.log(`round ${round}: ${problems.length} unresolved`);
  if (!problems.length) break;
  const w = make(layers), done = new Set();
  let changed = 0, reach;
  const best = (rel, must) => {
    let pick = null;
    for (const v of versions(rel)) {
      const c = overlaid(rel, v.text);
      if (!c) continue;
      if (must && !w.parse(`${R}/${rel}`, c.text).exports.has(must)) continue;
      const bad = score(w, rel, c.text).length;
      if (!pick || bad < pick.bad) pick = { ...c, rel, bad, at: v.at, label: v.label };
      if (bad === 0) break;
    }
    return pick;
  };
  for (const p of problems) {
    const options = [];
    const current = rel => score(w, rel, read(`${OUT}/${rel}`) ?? read(`${R}/${rel}`)).length;
    if (!done.has(p.from)) { const o = best(p.from); if (o && o.bad < current(p.from)) options.push(o); }
    if (p.kind === "name" && !done.has(p.target) && !done.has(p.from)) { const o = best(p.target, p.spec); if (o && o.bad <= current(p.target)) options.push(o); }
    if (p.kind !== "name" && !options.some(o => o.bad === 0)) for (const parent of (reach ??= walk(layers, ROOTS).seen)) {
      const rel = w.relOf(parent), target = `${R}/${p.from}`;
      if (!rel || !/\.tsx?$/.test(rel) || !w.parse(parent).imports.some(i => w.resolve(i.spec, parent) === target)) continue;
      for (const v of versions(rel)) { const c = overlaid(rel, v.text); if (c && !w.parse(parent, c.text).imports.some(i => w.resolve(i.spec, parent) === target) && !score(w, rel, c.text).length) { options.push({ ...c, rel, bad: 0, at: v.at, label: v.label }); break; } }
    }
    options.sort((a, b) => a.bad - b.bad || b.at - a.at);
    const o = options[0];
    if (!o) continue;
    const out = `${OUT}/${o.rel}`;
    if (read(out) === o.text) continue;
    fs.mkdirSync(path.dirname(out), { recursive: true });
    fs.writeFileSync(out, o.text);
    chosen[o.rel] = { label: o.label, how: o.how, bad: o.bad };
    done.add(o.rel);
    changed++;
  }
  fs.writeFileSync("chosen.json", JSON.stringify(chosen, null, 1));
  if (!changed) break;
}
for (const rel of Object.keys(chosen)) {
  const out = `${OUT}/${rel}`, kept = read(out), staged = `${STAGE}/tree/${rel}`;
  if (fs.existsSync(staged)) fs.copyFileSync(staged, out); else fs.rmSync(out);
  if (walk([OUT], ROOTS).problems.filter(relevant).length) fs.writeFileSync(out, kept);
  else { console.log("live is complete again:", rel); delete chosen[rel]; }
}
fs.writeFileSync("chosen.json", JSON.stringify(chosen, null, 1));
const rest = walk([OUT], ROOTS).problems.filter(relevant);
for (const p of rest) console.log(p.kind, p.spec, "<-", p.from, p.target ? "in " + p.target : "");
console.log("private files", Object.keys(chosen).length);
