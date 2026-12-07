/** 🔬 Replays the v3 matrix reload policy over results.jsonl and classifies every FAIL (A own stall, A prior stall in the same page session, or manual B/C override). Usage: node classify-fails.mjs <matrix-v3 dir> <2d|3d> <results.jsonl> */
import { pathToFileURL } from "node:url";
import { readFileSync } from "node:fs";
const [base, key, res] = process.argv.slice(2);
const { APPS } = await import(pathToFileURL(`${base}/apps.mjs`).href);
const { coreChecks } = await import(pathToFileURL(`${base}/checks-core.mjs`).href);
const { modelChecks } = await import(pathToFileURL(`${base}/checks-model.mjs`).href);
const { resultsChecks } = await import(pathToFileURL(`${base}/checks-results.mjs`).href);
const meta = new Map([...coreChecks(APPS[key]), ...modelChecks(APPS[key]), ...resultsChecks(APPS[key])].map(c => [c.id, c]));
const OVR0 = {
  "2d.sel.ctrl-subtractive": ["C", "precondition: needs the 2-entity selection left by sel.shift-additive; the reload after its timeout cleared it (checks-core.mjs:258)"],
  "2d.gumball.rotate-small": ["C", "fresh session, rotate ring visible in 2d.gumball.rotate-small.png, on/off image diff empty within 15 s; same path passes in gumball.rotate-large (lib.mjs:384-396, checks-core.mjs:459)"],
  "2d.gumball.scale-uniform": ["A-own", "in-window canvasPointerMove stall; 0 nodes moved; centroidShift=Infinity is an empty-array artefact (checks-core.mjs:448,451); history 5->0"],
  "2d.io.import-archive": ["A-dep", "no archive because io.export failed (checks-core.mjs:633-634)"],
  "3d.util.option-rotate": ["B?", "fresh session, no stall; Move and Move Planes toggles change the gizmo image, Rotate toggle-off does not; a 2-node Rotate toggle did change it in 3d.gumball.rotate-small (checks-core.mjs:373-391)"],
  "3d.util.option-scale-axes": ["B?", "fresh session, no stall; same as util.option-rotate (checks-core.mjs:373-391)"],
  "3d.util.option-uniform-scale": ["B?", "fresh session, no stall; same as util.option-rotate (checks-core.mjs:373-391)"],
  "3d.clip.copy-paste": ["A-own / B?", "hard stall 'stayed pending for 16384 turns' plus shell.documentTransfer.export-failed; cut-paste later passes in the same segment (checks-core.mjs:642)"],
  "3d.act.setActiveExample": ["A-own / B?", "Demo restore waited 1002 s behind an in-window noteShellCommand stall; House step logged 25 errors 'runtime live cleanup faulted' (checks-model.mjs:286-296)"],
  "3d.sel.marquee": ["A-own / C?", "in-window interactionSelect stall; Shift+drag as the 3D marquee gesture is an assumption (checks-core.mjs:283-291)"],
};
const OVR = { ...OVR0, "2d.util.option-scale-axes": ["A-own", "in-window canvasPointerUp stall during the option toggle (checks-core.mjs:373-391)"], "2d.util.option-uniform-scale": ["A-own", "in-window canvasPointerUp stall during the option toggle (checks-core.mjs:373-391)"] };
const STALL = /stall|refused|stayed pending|held fem|native-return/i;
const rows = readFileSync(res, "utf8").trim().split("\n").map(l => JSON.parse(l)).filter(r => r.area !== "boot");
let seg = 0, reloadNext = false, priorStall = null;
const out = [];
rows.forEach((r, i) => {
  const short = r.id.replace(`${key}.`, "");
  const m = meta.get(short);
  if (i > 0 && (m?.fresh || reloadNext)) { seg++; priorStall = null; }
  const own = !!r.stall || STALL.test(String(r.observed ?? ""));
  const prior = priorStall;
  if (own && !priorStall) priorStall = short;
  reloadNext = /^timeout after/.test(String(r.observed ?? "")) || short === "util.pan" || (short === "util.wheel-zoom" && key === "2d");
  if (r.status !== "FAIL") return;
  let cls, note;
  const K = `${key}.${short}`; if (OVR[K]) [cls, note] = OVR[K];
  else if (own) [cls, note] = ["A-own", "stall or refusal inside the check window"];
  else if (prior) [cls, note] = ["A-prior", `same page session as an earlier stall (${prior}); no reload since`];
  else [cls, note] = ["B/C?", "no stall in this session; needs a fresh rerun"];
  out.push(`| ${i + 1} | ${short} | ${cls} | seg${seg} | ${note.replace(/\|/g, "/")} | ${String(r.observed).slice(0, 120).replace(/\|/g, "/").replace(/\n/g, " ")} |`);
});
console.log(out.join("\n"));
console.log(`\n${out.length} FAIL rows, ${seg + 1} page-session segments`);
