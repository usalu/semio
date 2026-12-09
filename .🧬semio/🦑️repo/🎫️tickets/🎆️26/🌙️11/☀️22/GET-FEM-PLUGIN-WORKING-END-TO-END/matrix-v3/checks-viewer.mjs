/** 👁️ Viewer checks of the v3 matrix: standalone FEM viewer apps (ports 6088 and 6089) are read-only, drawn, and navigable. */
import { CAMERA_FRAME_BUDGET_MS } from "./budgets.mjs";
import { mk } from "./checks-core.mjs";
import { zoomEffect, zoomReturn } from "./lib.mjs";

export function viewerChecks(a) {
  const d = a.dim, K = [];
  const add = (...args) => K.push(mk(...args));
  const V = d === 2 ? "V2D" : "V3D";
  const inv = (...n) => ({ [d]: n.map(i => `${V}-${String(i).padStart(2, "0")}`) });
  add("viewer.role", "viewer", "Boot standalone viewer", "Role group shows Viewer pressed", inv(1), async x => {
    const p = await x.isPressed("Viewer"); const e = await x.page.getByRole("button", { name: "Editor", exact: true }).count();
    return { pass: p === true || (p === null && e === 0), observed: `Viewer pressed=${p} editorButtons=${e}` };
  }, { static: true });
  add("viewer.model-drawn", "viewer", "Read-only Model window", "Scene drawn (more than 4 distinct colours)", d === 2 ? { 2: ["V2D-04", "E2D-138"] } : inv(4), async x => {
    const c = await x.drawn(); const view = await x.page.locator(`[aria-label="${a.viewLabel}"]`).count();
    return { pass: c > 4 && view > 0, observed: `distinctColors=${c} view=${view}` };
  }, { static: true });
  add("viewer.no-editor-chrome", "viewer", "Look for Utilities, Inspection, Results; open the Actions palette", "No enabled Utilities, no Inspection panel, no Results window; the palette lists only read-only framework verbs (Copy, Export/Import Document), never an editing action", inv(3, 7), async x => {
    const found = [], disabled = [];
    for (const n of [/^Utilities/, /^Inspection$/]) { const l = x.page.getByRole("button", { name: n }); if (await l.count()) { if (await l.first().isEnabled()) found.push(String(n)); else disabled.push(String(n)); } }
    if (await x.page.getByRole("tab", { name: "Results" }).count()) found.push("tab Results");
    const actions = x.page.getByRole("button", { name: /^Actions/ }); let items = [];
    if (await actions.count()) {
      await actions.first().click(); await x.until(async () => (await x.page.locator("[role=tree] [role=treeitem]").count()) > 0, 4000, 40);
      items = await x.page.evaluate(() => [...document.querySelectorAll("[role=tree] [role=treeitem]")].map(e => e.textContent.trim()));
      await actions.first().click(); await x.until(async () => (await x.page.locator("[role=tree] [role=treeitem]").count()) === 0, 3000, 40);
    }
    const READ_ONLY = ["Copy", "Export Document", "Import Document…", "Dokument exportieren", "Dokument importieren…", "Kopieren"];
    const editing = items.filter(t => !READ_ONLY.includes(t));
    return { pass: found.length === 0 && editing.length === 0, observed: `enabled editor-only controls=[${found}] present-but-disabled=[${disabled}] palette=[${items}] editing=[${editing}]` };
  }, { static: true });
  add("viewer.mesh-overlay", "viewer", "Model overlay", "Muted mesh/edge pixels drawn; where the viewer offers an overlay toggle, switching it changes the image and switching back restores it", inv(5), async x => {
    const t = await x.analyze(a.modelClip, "r<200&&g<200&&b<200");
    const find = () => x.page.getByRole("switch", { name: /mesh|overlay|edge/i }).or(x.page.getByRole("checkbox", { name: /mesh|overlay|edge/i })).first();
    let sw = find(), opened = false;
    if (!(await sw.count()) && (await x.btn(/^(Settings|Einstellungen)$/, false).count())) { opened = await x.panel("Settings", true); await x.until(async () => (await find().count()) > 0, 2000, 40); sw = find(); }
    if (!(await sw.count())) return { pass: t.n > 200, observed: `no overlay toggle offered (Settings searched=${opened}); non-light pixels=${t.n} colors=${t.colors}` };
    await x.stable(a.modelClip, 5000, 150); const h0 = await x.hash(), was = await x.isOn(sw);
    const t1 = Date.now(); await x.tap(sw); const ms = await x.changed(h0, null, 5000); if (ms >= 0) x.fx(Date.now() - t1);
    await x.stable(a.modelClip, 5000, 150); const h1 = await x.hash(), now = await x.isOn(sw);
    await x.tap(sw); const back = await x.equals(h0, 5000);
    if (opened) await x.panel("Settings", false);
    return { pass: ms >= 0 && now !== was && back >= 0 && t.n > 200, observed: `overlay toggle ${was} -> ${now}, image changed after ${ms} ms (${h0} -> ${h1}), restored after ${back} ms; non-light pixels=${t.n}` };
  });
  add("viewer.wheel-zoom", "viewer", "Wheel over Model, then back", "Structure spread changes by more than 5 percent and returns within 15 percent when the wheel is reversed", inv(6), async x => {
    await x.stable(a.modelClip, 6000, 150); const s0 = await x.structure(); await x.page.mouse.move(...a.wheel);
    const w = await x.wheelZoom(-500), ms = w.ms; if (ms >= 0) x.lat(ms);
    await x.stable(a.modelClip, 6000, 150); const s1 = await x.structure(); await x.page.mouse.wheel(0, 500); await x.stable(a.modelClip, 6000, 150); const s2 = await x.structure();
    const measurable = s0.n > 50, r1 = zoomEffect(s0, s1), r2 = zoomReturn(s0, s2);
    return { pass: ms >= 0 && (!measurable || (Math.abs(r1 - 1) > 0.05 && Math.abs(r2 - 1) < 0.15)), observed: `first change after ${ms} ms${w.cam ? ` (in page: draw submitted after ${w.cam.submitMs.toFixed(0)} ms, next frame at ${w.cam.frameMs.toFixed(0)} ms)` : " (image probe)"}; ${measurable ? `zoom x${r1.toFixed(2)} (${r1 > 1 ? "zoom in" : "zoom out"}) then x${r2.toFixed(2)} of the start after reversing` : "structure pixels not detected, image change only"}; pixels ${s0.n}/${s1.n}/${s2.n}` };
  }, { interactiveMs: CAMERA_FRAME_BUDGET_MS });
  add("viewer.drag-camera", "viewer", "Drag in Model with left, middle, right button", d === 2 ? "Left drag pans: the structure shifts collinearly with the drag and returns when dragged back" : "Left drag orbits: the image changes by 500+ pixels and returns when dragged back", inv(6), async x => {
    const seen = [], v = d === 2 ? [100, 50] : [120, 0], from = [500, 600];
    let primary;
    for (const button of ["left", "middle", "right"]) {
      const m = await x.gesture(from, v, { button, n: 8, dt: 100 }), r = d === 2 ? x.panVerdict(m, v) : x.orbitVerdict(m);
      seen.push(`${button}: ${r.pass ? "ok" : "no"} (${r.text})`); if (button === "left") primary = r;
    }
    return { pass: primary.pass, observed: seen.join(" | ") };
  }, { interactiveMs: CAMERA_FRAME_BUDGET_MS });
  if (d === 3) add("viewer.pan-and-left-orbit", "viewer", "Shift+middle drag and left drag", "Camera pans (structure shifts collinearly) and orbits (image changes and returns)", inv(5), async x => {
    const pv = [80, 40], pan = await x.gesture([500, 600], pv, { button: "middle", mod: "Shift", n: 8 }), pr = x.panVerdict(pan, pv);
    const orbit = await x.gesture([600, 600], [120, 0], { n: 8 }), or = x.orbitVerdict(orbit);
    return { pass: pr.pass && or.pass, observed: `pan: ${pr.text} | left orbit: ${or.text}` };
  }, { interactiveMs: CAMERA_FRAME_BUDGET_MS });
  add("viewer.read-only", "viewer", "Click model, press Delete", "No selection UI, model unchanged", inv(4), async x => {
    await x.stable(a.modelClip, 6000, 150); const h0 = await x.hash(); await x.hoverClick(...a.wheel, { hover: 800 }); await x.page.keyboard.press("Delete"); await x.stable(a.modelClip, 4000, 150);
    const insp = await x.page.getByRole("button", { name: "Inspection", exact: true }).count(); const h1 = await x.hash();
    return { pass: insp === 0 && h0 === h1, observed: `inspection buttons=${insp} imageSame=${h0 === h1}` };
  }, { static: true });
  add("viewer.caption", "viewer", "Live results caption", "Caption naming the load case is shown above the model", inv(6), async x => {
    const c = await x.caption(); return { pass: /^(Case|Lastfall): /.test(c), observed: `caption=${JSON.stringify(c)}` };
  }, { static: true });
  return K;
}
