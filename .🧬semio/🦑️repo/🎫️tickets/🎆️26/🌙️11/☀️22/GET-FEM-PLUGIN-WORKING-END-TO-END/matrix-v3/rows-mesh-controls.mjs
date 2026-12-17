/** 🧭 Mesh-control rows of the v3 matrix: the Mesh panel (element order, global size and its range error, singularities, local mesh sizes, mesh-quality readout, adaptive refinement with its history), the Results solver rows (direct and iterative, eigenvalue tolerance, 2D formulation), the contour error estimate and the German mesh labels. Each row drives the FEM editor in the browser and asserts on the page. */
import { mk } from "./checks-core.mjs";
import { adaptiveWaitMs } from "./budgets.mjs";

const UI = { interactiveMs: 1500 };
const near = (v, want) => Number.isFinite(Number(v)) && String(v).trim() !== "" && Math.abs(Number(v) - Number(want)) <= 1e-9 * Math.max(1, Math.abs(Number(want)));
const ADAPTIVE_STOP = /Stopped Because\s+(Target error reached|Pass limit reached|Element budget reached|No element asks for refinement)/;

export function meshControlChecks(a) {
  const d = a.dim, K = [];
  const add = (id, area, action, expected, run, o = {}) => K.push(mk(id, area, action, expected, { 2: [], 3: [] }, run, { ...UI, ...o }));
  const field = (x, role, name) => x.page.getByRole(role, { name, exact: true }).first();
  const meshUp = async x => (await x.page.locator(`[id*="fem${d}d-play-mesh"]`).count()) > 0;
  const openMesh = async x => {
    if (await meshUp(x)) return true;
    const names = /^(Mesh|Netz)$/;
    if (!(await x.visible(x.page.getByRole("tab", { name: names }).first()))) await x.panel("Settings", true);
    if ((await x.until(() => meshUp(x), 3000, 40)) >= 0) return true;
    const tab = x.page.getByRole("tab", { name: names }).first(), button = x.btn(names, false).first();
    if (await x.visible(tab)) await x.tap(tab);
    else if (await x.visible(button)) await x.tap(button);
    else return false;
    return (await x.until(() => meshUp(x), 10000, 40)) >= 0;
  };
  const tog = (x, suffix) => x.page.locator(`[id$="fem${d}d-play-mesh.${suffix}.control"]`).first();
  const pressedOf = async loc => (await loc.getAttribute("aria-pressed")) === "true";
  const typeNum = async (x, label, value) => {
    const f = field(x, "spinbutton", label);
    if (!(await x.visible(f))) return null;
    await f.fill(value === null ? "" : String(value)); await f.press("Enter");
    return f;
  };
  const numAt = (x, label, want) => x.until(async () => {
    const v = (await field(x, "spinbutton", label).inputValue().catch(() => "")).trim();
    return want === null ? v === "" : near(v, want);
  }, 15000, 60);
  const choose = async (x, name, want) => {
    const c = field(x, "combobox", name);
    if (!(await x.visible(c))) return { ok: false, why: `${name} missing` };
    const r = await x.chooseOption(c, want);
    return r.ok ? { ok: true, c, picked: r.picked } : { ok: false, why: `option ${want} not in [${r.options}]` };
  };
  const shown = async (x, labels) => { const t = await x.text(); return labels.filter(s => !t.includes(s)); };

  add("mesh.panel-open", "mesh", "Open the Mesh panel", "Sections Mesh Settings, Singularities, Adaptive Refinement, Local Mesh Sizes and Mesh Quality shown", async x => {
    if (!(await openMesh(x))) return { pass: false, observed: "Mesh panel tab not reachable" };
    const miss = await shown(x, ["Mesh Settings", "Singularities", "Adaptive Refinement", "Local Mesh Sizes", "Mesh Quality"]);
    return { pass: miss.length === 0, observed: `missing=[${miss}]` };
  });

  add("mesh.order", "mesh", "Mesh > Element Order > Quadratic", "Element Order reads back Quadratic and the mesh quality readout reports elements", async x => {
    if (!(await openMesh(x))) return { pass: false, observed: "Mesh panel tab not reachable" };
    const r = await choose(x, "Element Order", /^Quadratic$|^Quadratisch$/);
    if (!r.ok) return { pass: false, observed: r.why };
    const got = await x.until(async () => /Quadratic|Quadratisch/.test((await r.c.textContent()) ?? ""), 20000, 60);
    const quality = await x.until(async () => /Elements\s+\d+/.test(await x.text()), 300000, 300);
    return { pass: got >= 0 && quality >= 0, observed: `picked ${r.picked}; readback "${((await r.c.textContent()) ?? "").trim()}"; quality readout ${quality >= 0 ? "shown" : "missing"}` };
  }, { slow: d === 3, timeout: 400000, after: async x => { if (await openMesh(x)) await choose(x, "Element Order", /^Linear$/); } });

  add("mesh.global-size", "mesh", "Mesh > Global Mesh Size = 0.8, then empty", "Readback 0.8; an empty commit clears the optional size back to Automatic", async x => {
    if (!(await openMesh(x))) return { pass: false, observed: "Mesh panel tab not reachable" };
    if (!(await typeNum(x, "Global Mesh Size", 0.8))) return { pass: false, observed: "Global Mesh Size missing" };
    const set = await numAt(x, "Global Mesh Size", 0.8);
    await typeNum(x, "Global Mesh Size", null);
    const cleared = await numAt(x, "Global Mesh Size", null);
    return { pass: set >= 0 && cleared >= 0, observed: `0.8 read back after ${set} ms; cleared after ${cleared} ms` };
  }, { after: async x => { if (await openMesh(x)) await typeNum(x, "Global Mesh Size", null); } });

  add("mesh.range-error", "mesh", "Mesh > Global Mesh Size = 0 (open lower bound)", "The out-of-range edit is refused (draft kept with the edit-not-applied notice, or the range error row); empty commit clears", async x => {
    if (!(await openMesh(x))) return { pass: false, observed: "Mesh panel tab not reachable" };
    if (!(await typeNum(x, "Global Mesh Size", 0))) return { pass: false, observed: "Global Mesh Size missing" };
    const err = await x.until(async () => /could not be applied|Outside the allowed range|Außerhalb des zulässigen Bereichs/.test(await x.text()), 15000, 60);
    await typeNum(x, "Global Mesh Size", null);
    const cleared = await numAt(x, "Global Mesh Size", null);
    return { pass: err >= 0 && cleared >= 0, observed: `range error after ${err} ms; cleared after ${cleared} ms` };
  }, { after: async x => { if (await openMesh(x)) await typeNum(x, "Global Mesh Size", null); } });

  add("mesh.singularity-mode", "mesh", "Mesh > Singularity Handling > Detect", "Readback Detect, then back to the default Refine", async x => {
    if (!(await openMesh(x))) return { pass: false, observed: "Mesh panel tab not reachable" };
    const r = await choose(x, "Singularity Handling", /^Detect$|^Erkennen$/);
    if (!r.ok) return { pass: false, observed: r.why };
    const got = await x.until(async () => /Detect|Erkennen/.test((await r.c.textContent()) ?? ""), 20000, 60);
    return { pass: got >= 0, observed: `picked ${r.picked}; readback "${((await r.c.textContent()) ?? "").trim()}" after ${got} ms` };
  }, { after: async x => { if (await openMesh(x)) await choose(x, "Singularity Handling", /^Refine$|^Verfeinern$/); } });

  add("mesh.point-loads", "mesh", "Mesh > Refine at Point Loads (toggle off, then on)", "Switch flips and returns to its default On", async x => {
    if (!(await openMesh(x))) return { pass: false, observed: "Mesh panel tab not reachable" };
    const sw = tog(x, "point-loads");
    if (!(await x.visible(sw))) return { pass: false, observed: "Refine at Point Loads toggle missing" };
    const before = await pressedOf(sw);
    await x.tap(sw); const off = await x.until(async () => (await pressedOf(sw)) !== before, 15000, 60);
    await x.tap(sw); const back = await x.until(async () => (await pressedOf(sw)) === before, 15000, 60);
    return { pass: off >= 0 && back >= 0, observed: `default ${before}; flipped after ${off} ms; restored after ${back} ms` };
  });

  add("mesh.local-size-add", "mesh", "Mesh > Local Mesh Sizes > Add Node Size, then Remove", "A Remove row appears for the new size and is removed again", async x => {
    if (!(await openMesh(x))) return { pass: false, observed: "Mesh panel tab not reachable" };
    const addBtn = x.page.getByRole("button", { name: /^(Add Node Size|Netzweite am Knoten hinzufügen)$/ }).first();
    if (!(await x.visible(addBtn))) return { pass: false, observed: "Add Node Size button missing" };
    const remove = () => x.page.getByRole("button", { name: /^(Remove|Entfernen)$/ });
    const before = await remove().count();
    await x.tap(addBtn);
    const grew = await x.until(async () => (await remove().count()) > before, 15000, 60);
    if (grew < 0) return { pass: false, observed: `no new size row (Remove buttons stayed at ${before})` };
    await x.tap(remove().last());
    const shrank = await x.until(async () => (await remove().count()) === before, 15000, 60);
    return { pass: shrank >= 0, observed: `Remove buttons ${before} -> ${before + 1} after ${grew} ms -> ${before} after ${shrank} ms` };
  }, { after: async x => { if (await openMesh(x)) { const r = x.page.getByRole("button", { name: /^(Remove|Entfernen)$/ }); if ((await r.count()) > 0) await x.tap(r.last()).catch(() => {}); } } });

  add("mesh.quality", "mesh", "Read the Mesh Quality readout of the solved document", "Elements (> 0), Smallest Angle, Largest Aspect Ratio, Edge Length Range and Angle Distribution shown for the mesh", async x => {
    if (!(await openMesh(x))) return { pass: false, observed: "Mesh panel tab not reachable" };
    await x.until(async () => /Elements\s+\d+/.test(await x.text()), 90000, 300);
    const miss = await shown(x, ["Mesh Quality", "Smallest Angle", "Largest Aspect Ratio", "Edge Length Range", "Angle Distribution"]);
    const elements = Number(((await x.text()).match(/Elements\s+(\d+)/) ?? [])[1] ?? 0);
    return { pass: miss.length === 0 && elements > 0, observed: `missing=[${miss}] elements=${elements}` };
  }, { timeout: 120000 });

  add("mesh.adaptive-history", "mesh", "Mesh > Adaptive Refinement > Enabled, Target Error 1, Iterations 2", "Adaptive Passes history appears with Pass 1/2 and a stop reason (not Running)", async x => {
    if (!(await openMesh(x))) return { pass: false, observed: "Mesh panel tab not reachable" };
    const on = tog(x, "adaptive-enabled");
    if (!(await x.visible(on))) return { pass: false, observed: "Adaptive Enabled toggle missing" };
    if ((await x.solved(adaptiveWaitMs(d))) < 0) return { pass: false, observed: "the initial analysis never settled, so the settings edits would be refused" };
    await typeNum(x, "Target Error (%)", 1); const t1 = await numAt(x, "Target Error (%)", 1);
    await typeNum(x, "Adaptive Iterations", 2); const t2 = await numAt(x, "Adaptive Iterations", 2);
    if (t1 < 0 || t2 < 0) return { pass: false, observed: `Target Error ${t1 >= 0 ? "applied" : "refused"}, Adaptive Iterations ${t2 >= 0 ? "applied" : "refused"}` };
    if (!(await pressedOf(on))) await x.tap(on);
    const started = await x.until(async () => /Adaptive Passes/.test(await x.text()), adaptiveWaitMs(d), 1500);
    const stopped = await x.until(async () => ADAPTIVE_STOP.test(await x.text()), adaptiveWaitMs(d), 1500);
    const t = await x.text();
    return { pass: started >= 0 && stopped >= 0 && /Pass\s+1\/2/.test(t), observed: `history after ${started} ms; stop reason after ${stopped} ms; Pass 1/2 ${/Pass\s+1\/2/.test(t) ? "shown" : "missing"}` };
  }, { slow: true, timeout: 4 * adaptiveWaitMs(d), after: async x => { if (await openMesh(x)) { const on = tog(x, "adaptive-enabled"); if ((await x.visible(on)) && (await pressedOf(on))) await x.tap(on); await typeNum(x, "Target Error (%)", 5); await typeNum(x, "Adaptive Iterations", 3); } } });

  add("solver.default", "results", "Results > Analysis > Solver shows Direct", "Solver reads Direct; Residual Limit and Eigenvalue Tolerance shown; iterative-only rows hidden", async x => {
    if (!(await x.panel("Results", true))) return { pass: false, observed: "Results panel not reachable" };
    const s = await choose(x, "Solver", /^Direct\b|^Direkt\b/);
    if (!s.ok) return { pass: false, observed: s.why };
    const showing = await x.until(async () => (await field(x, "spinbutton", "Residual Limit").count()) > 0 && (await field(x, "spinbutton", "Eigenvalue Tolerance").count()) > 0, 15000, 60);
    const hidden = (await field(x, "spinbutton", "Solver Tolerance").count()) === 0 && (await field(x, "combobox", "Preconditioner").count()) === 0;
    return { pass: showing >= 0 && hidden, observed: `picked ${s.picked}; residual and eigen rows ${showing >= 0 ? "shown" : "missing"}; iterative rows ${hidden ? "hidden" : "visible"}` };
  });

  add("solver.iterative-rows", "results", "Results > Analysis > Solver > Iterative, then Direct", "Solver Tolerance, Solver Iteration Limit and Preconditioner appear for Iterative and vanish for Direct", async x => {
    if (!(await x.panel("Results", true))) return { pass: false, observed: "Results panel not reachable" };
    const up = await choose(x, "Solver", /^Iterative\b|^Iterativ\b/);
    if (!up.ok) return { pass: false, observed: up.why };
    const appear = await x.until(async () => (await field(x, "spinbutton", "Solver Tolerance").count()) > 0 && (await field(x, "combobox", "Preconditioner").count()) > 0, 15000, 60);
    await choose(x, "Solver", /^Direct\b|^Direkt\b/);
    const vanish = await x.until(async () => (await field(x, "combobox", "Preconditioner").count()) === 0, 15000, 60);
    return { pass: appear >= 0 && vanish >= 0, observed: `iterative rows after ${appear} ms; hidden again after ${vanish} ms` };
  }, { after: async x => { if (await x.panel("Results", true)) await choose(x, "Solver", /^Direct\b|^Direkt\b/); } });

  add("solver.eigen", "results", "Results > Analysis > Eigenvalue Tolerance = 0.00001", "Readback 0.00001; default 0.000001 restored", async x => {
    if (!(await x.panel("Results", true))) return { pass: false, observed: "Results panel not reachable" };
    if (!(await typeNum(x, "Eigenvalue Tolerance", 0.00001))) return { pass: false, observed: "Eigenvalue Tolerance missing" };
    const set = await x.until(async () => near(await field(x, "spinbutton", "Eigenvalue Tolerance").inputValue().catch(() => ""), 0.00001), 60000, 200);
    await typeNum(x, "Eigenvalue Tolerance", 0.000001);
    const back = await x.until(async () => near(await field(x, "spinbutton", "Eigenvalue Tolerance").inputValue().catch(() => ""), 0.000001), 60000, 200);
    return { pass: set >= 0 && back >= 0, observed: `1e-5 read back after ${set} ms; default restored after ${back} ms` };
  }, { timeout: 180000 });

  if (d === 2) add("solver.formulation", "results", "Results > Analysis > Formulation > Plane Strain", "Readback Plane Strain, then default Plane Stress", async x => {
    if (!(await x.panel("Results", true))) return { pass: false, observed: "Results panel not reachable" };
    const r = await choose(x, "Formulation", /^Plane Strain$|^Ebener Verzerrungszustand$/);
    if (!r.ok) return { pass: false, observed: r.why };
    const got = await x.until(async () => /Plane Strain|Ebener Verzerrungszustand/.test((await r.c.textContent()) ?? ""), 60000, 100);
    return { pass: got >= 0, observed: `picked ${r.picked}; readback "${((await r.c.textContent()) ?? "").trim()}" after ${got} ms` };
  }, { timeout: 240000, after: async x => { if (await x.panel("Results", true)) await choose(x, "Formulation", /^Plane Stress$|^Ebener Spannungszustand$/); } });

  add("contour.error-estimate", "results", "Results > Contour > Error estimate", "Contour reads back Error estimate and the results settle; default contour restored", async x => {
    if (!(await x.panel("Results", true))) return { pass: false, observed: "Results panel not reachable" };
    const c = field(x, "combobox", "Contour");
    if (!(await x.visible(c))) return { pass: false, observed: "Contour selector missing" };
    const h0 = await x.hash(a.resultsClip);
    const r = await x.chooseOption(c, /^Error estimate$|^Fehlerschätzung$/);
    if (!r.ok) return { pass: false, observed: `option Error estimate not in [${r.options}]` };
    const got = await x.until(async () => /Error estimate|Fehlerschätzung/.test((await c.textContent()) ?? ""), 20000, 60);
    const settled = await x.solved(120000);
    const drew = await x.changed(h0, null, 30000, a.resultsClip);
    return { pass: got >= 0 && settled >= 0, observed: `readback after ${got} ms; settled after ${settled} ms; image changed ${drew >= 0 ? `after ${drew} ms` : "no"}` };
  }, { timeout: 240000, after: async x => { if (await x.panel("Results", true)) await x.chooseOption(field(x, "combobox", "Contour"), undefined, { other: "Error estimate" }).catch(() => {}); } });

  add("lang-mesh.de", "language", "Settings > Language > Deutsch, then Mesh and Results", "Mesh and solver rows German (Netzeinstellungen, Elementordnung, Adaptive Verfeinerung, Restkraftgrenze); English mesh labels gone", async x => {
    const ms = await x.setLanguage("Deutsch");
    if (ms < 0) return { pass: false, observed: "language switch to Deutsch did not complete" };
    if (!(await openMesh(x))) return { pass: false, observed: "Mesh panel tab not reachable in German" };
    const t = await x.text();
    const want = ["Netzeinstellungen", "Elementordnung", "Globale Netzweite", "Adaptive Verfeinerung"].filter(s => !t.includes(s));
    const gone = ["Mesh Settings", "Element Order", "Global Mesh Size", "Adaptive Refinement"].filter(s => t.includes(s));
    const results = x.btn(/^(Results|Ergebnisse)$/, false).first();
    if ((await results.getAttribute("aria-pressed")) !== "true") await x.tap(results);
    const solver = (await x.until(async () => (await x.text()).includes("Restkraftgrenze"), 15000, 100)) >= 0;
    return { pass: want.length === 0 && gone.length === 0 && solver, observed: `German missing=[${want}]; English left=[${gone}]; Restkraftgrenze ${solver ? "shown" : "missing"}` };
  }, { after: async x => { await x.setLanguage("English").catch(() => {}); } });

  add("lang-mesh.en", "language", "Settings > Language > Deutsch, then English (mesh rows)", "English mesh labels return and German ones are gone", async x => {
    if ((await x.setLanguage("Deutsch")) < 0) return { pass: false, observed: "language switch to Deutsch did not complete" };
    if ((await x.setLanguage("English")) < 0) return { pass: false, observed: "language switch to English did not complete" };
    if (!(await openMesh(x))) return { pass: false, observed: "Mesh panel tab not reachable in English" };
    const t = await x.text();
    const miss = ["Mesh Settings", "Element Order", "Adaptive Refinement"].filter(s => !t.includes(s));
    const left = ["Netzeinstellungen", "Elementordnung", "Adaptive Verfeinerung"].filter(s => t.includes(s));
    return { pass: miss.length === 0 && left.length === 0, observed: `English missing=[${miss}]; German left=[${left}]` };
  });

  return K;
}
