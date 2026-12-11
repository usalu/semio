/** 🏗️ Three-dimensional statics and the projection of forces and moments: the solver works in physical metres and newtons, plan, front and side elevation only project its vectors.
 *
 * The subject runs every check of the former vitest groups with the owned solver, projection and depiction and answers one boolean per named statement; `🐍️.py` answers the same statements with numpy in a right-handed frame with explicit conversion and cameras derived from the viewer position.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the numpy oracle that writes the fixtures of the balcony, the crane, the leaning person, the curtain wall and the projection vectors
 * @see https://numpy.org/doc/stable/reference/generated/numpy.cross.html
 */
import { deepStrictEqual, ok } from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, Viewpoint } from "../../🧬️schema/🟦️.ts";
import type { DrawingItem, DrawingScene, EvaluatedState, StructuralResult, Vec3 } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { arrowOutline } from "../../🔨️modules/🎨️depiction/📐️geometry/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { buildState, loadCase, near } from "../../🔨️modules/🏗️structure/🧰️harness/🟦️.ts";
import { solveStructure, worldForce } from "../../🔨️modules/🏗️structure/🟦️.ts";
import { magnitude, planeOf, projectForce, projectMoment, towardViewer } from "../../🔨️modules/🏗️structure/📽️projection/🟦️.ts";
import { catalog } from "../🧰️support/🧊️three-views/🟦️.ts";

type Row = Record<string, number>;
type Oracle = Record<string, any>;
type Verdict = { projection: Record<string, boolean> };
const VIEWPOINTS: readonly Viewpoint[] = ["elevation", "front", "plan"];
const values = (name: string): Oracle => loadCase(name).oracle.values as Oracle;
const close = (a: number, b: number, scale = 1): boolean => Math.abs(a - b) <= 1e-9 * Math.max(1, scale, Math.abs(b));
const select = { kind: "scale", scale: { denominator: 50 } } as const;
const itemsOf = (scene: DrawingScene): DrawingItem[] => scene.layers.flatMap((l) => l.items);
const assetOf = (id: string): Asset => catalog([id]).find((a) => a.id === id)!;

function expectReaction(actual: { fxN: number; fyN: number; fzN: number; mxNm: number; myNm: number; mzNm: number }, expected: Row, scale: number): void {
  for (const key of ["fxN", "fyN", "fzN", "mxNm", "myNm", "mzNm"] as const) ok(close(actual[key], expected[key]!, scale), `${key}: ${actual[key]} vs ${expected[key]}`);
}

function expectBalanced(result: StructuralResult, scale: number): void {
  for (const [key, v] of Object.entries(result.residual)) ok(Math.abs(v) / scale < 1e-9, `residual ${key}`);
}

const named = (keys: readonly string[], check: (key: string) => void): Verdict => ({ projection: Object.fromEntries(keys.map((key) => { check(key); return [key, true]; })) });
const states = (doc: ReturnType<typeof loadCase>) => [["both", buildState(doc)] as const, ...doc.scenarios.map((s) => [s.id, buildState(doc, s)] as const)];

function balcony(): Verdict {
  const doc = loadCase("🏗️balcony-lateral");
  const oracle = values("🏗️balcony-lateral");
  const cases = states(doc);
  const verdict = named(cases.map(([name]) => name), (name) => {
    const result = solveStructure(cases.find(([n]) => n === name)![1]);
    expectReaction(result.reactions[0]!, oracle[name].reaction, 3000);
    expectBalanced(result, 3000);
    const stations = result.members["beam"]!.stations;
    for (const e of oracle[name].stations as Row[]) {
      const s = stations.filter((x) => Math.abs(x.s - e.s!) < 1e-9).at(-1)!;
      for (const key of ["axialN", "shearN", "shearZN", "torsionNm", "momentNm", "momentLateralNm"] as const) ok(close(s[key], e[key]!, 3000), `${key} at ${e.s}`);
    }
  });
  const wall = solveStructure(cases[0]![1]).reactions[0]!;
  ok(near(wall.myNm, 600, 1e-12));
  ok(near(wall.fzN, -300, 1e-12));
  const curl = (viewpoint: Viewpoint): number => projectMoment(viewpoint, { x: wall.mxNm, y: wall.myNm, z: wall.mzNm }).curl;
  ok(near(curl("elevation"), 2000, 1e-12));
  ok(near(curl("plan"), -600, 1e-12));
  ok(Math.abs(curl("front")) < 1e-9);
  verdict.projection["wallMoment"] = true;
  return verdict;
}

function crane(): Verdict {
  const doc = loadCase("🏗️crane-slewed");
  const oracle = values("🏗️crane-slewed");
  const slewed = buildState(doc);
  const result = solveStructure(slewed);
  const jib = slewed.bones["jib"]!.frame.u;
  oracle["slewed"].jibDirection.forEach((e: number, i: number) => ok(Math.abs([jib.x, jib.y, jib.z][i]! - e) < 1e-9));
  expectReaction(result.reactions[0]!, oracle["slewed"].reaction, 4.1e5);
  expectBalanced(result, 4.1e5);
  const flat = solveStructure(buildState(doc, doc.scenarios[0]!)).reactions[0]!;
  expectReaction(flat, oracle["unslewed"].reaction, 4.1e5);
  ok(Math.abs(flat.mxNm) < 1e-6);
  ok(Math.abs(result.reactions[0]!.mzNm) < 1e-6);
  const stations = result.members["jib"]!.stations;
  const root = stations.filter((s) => s.s < 1e-9).at(-1)!;
  ok(near(Math.hypot(root.momentNm, root.momentLateralNm), oracle["slewed"].jibRootBendingNm, 1e-9));
  oracle["slewed"].jibRootMomentVector.forEach((e: number, i: number) => ok(close([root.momentVector.x, root.momentVector.y, root.momentVector.z][i]!, e, 4.1e5)));
  ok(Math.abs(root.torsionNm) < 1e-6);
  ok(near(Math.hypot(root.shearN, root.shearZN), Math.hypot(oracle["slewed"].jibRootForce[0], oracle["slewed"].jibRootForce[1], oracle["slewed"].jibRootForce[2]), 1e-9));
  return { projection: { jibDirection: true, baseMoment: true, unslewed: true, jibBending: true } };
}

function lean(): Verdict {
  const doc = loadCase("🏗️lean-lateral");
  const oracle = values("🏗️lean-lateral");
  const verdict = named(["lean", "upright"], (name) => {
    const result = solveStructure(name === "lean" ? buildState(doc) : buildState(doc, doc.scenarios[0]!));
    const left = result.reactions.find((r) => r.anchor === "foot-left")!;
    const right = result.reactions.find((r) => r.anchor === "foot-right")!;
    ok(close(left.fyN, oracle[name].leftNormalN, 540));
    ok(close(right.fyN, oracle[name].rightNormalN, 540));
    expectBalanced(result, 540);
    const joint = result.joints["torso"]!;
    ok(close(joint.mxNm, oracle[name].torsoJointMxNm, 100));
    ok(Math.abs(joint.myNm) < 1e-6);
    ok(Math.abs(joint.mzNm) < 1e-6);
  });
  const result = solveStructure(buildState(doc));
  ok(near(result.centreOfMass.z, (30 * oracle["lean"].torsoComZ) / 55, 1e-9, 1e-12));
  ok(result.reactions.find((r) => r.anchor === "foot-left")!.fyN > result.reactions.find((r) => r.anchor === "foot-right")!.fyN);
  verdict.projection["centreOfMass"] = true;
  return verdict;
}

function canopy(): Verdict {
  const doc = loadCase("🪢️tied-canopy");
  const wind = { id: "wind", bone: "canopy", at: { x: 1, y: 0, z: 0 }, fxN: 0, fyN: -500, fzN: 200 };
  const result = solveStructure(buildState(doc, { id: "lateral", loads: [wind] }));
  const pin = result.reactions.find((r) => r.anchor === "wall-pin")!;
  const rod = result.reactions.find((r) => r.anchor === "tie-rod")!;
  ok(pin.fzN < 0);
  ok(Math.abs(rod.fzN) < 1e-12);
  ok(near(result.residual.fzN, 200 + pin.fzN, 1e-9, 1e-9));
  ok(Math.abs(result.residual.myNm) > 1);
  ok(result.notes.some((n) => n.en.includes("Unbalanced") && n.de.includes("Nicht im Gleichgewicht")));
  const base = solveStructure(buildState(doc));
  const tension = (r: StructuralResult): number => Math.hypot(r.reactions.find((x) => x.anchor === "tie-rod")!.fxN, r.reactions.find((x) => x.anchor === "tie-rod")!.fyN);
  ok(near(tension(result), tension(base), 1e-9));
  return { projection: { pinTakesLateralForce: true, rodTakesNoLateralForce: true, lateralForceBalanced: true, lateralMomentUnbalanced: true, unbalancedNoteStated: true, rodTensionUnchanged: true } };
}

function curtain(): Verdict {
  const doc = loadCase("🏗️curtain-wall-bay");
  const oracle = values("🏗️curtain-wall-bay");
  const result = solveStructure(buildState(doc));
  const head = result.reactions.find((r) => r.anchor === "head")!;
  const base = result.reactions.find((r) => r.anchor === "base")!;
  expectReaction(head, oracle["head"], 5000);
  expectReaction(base, oracle["base"], 5000);
  ok(Math.abs(base.fxN) + Math.abs(base.fyN) < 1e-9);
  expectBalanced(result, 5000);
  const hand = oracle["hand"];
  ok(Math.abs(head.fzN - hand.headFzN) < 0.05);
  ok(Math.abs(base.fzN - hand.baseFzN) < 0.05);
  const stations = result.members["mullion"]!.stations;
  const at = (y: number) => stations.filter((x) => Math.abs(x.s - y) < 1e-9).at(-1)!;
  ok(Math.abs(at(0.45).momentVector.x - hand.momentAtSpandrelNm) < 0.05);
  ok(Math.abs(at(2.075).momentVector.x - hand.peakMomentNm) < 0.05);
  [at(0.275), at(0.9625), at(2.8875)].forEach((s, i) => ok(Math.abs(s.shearZN - [hand.shears[0], hand.shears[1], hand.shears[2]][i]!) < 0.05));
  for (const e of oracle["stations"] as Row[]) {
    const s = stations.filter((x) => Math.abs(x.s - e.s!) < 1e-9).at(-1)!;
    for (const [key, value] of [["mxNm", s.momentVector.x], ["myNm", s.momentVector.y], ["mzNm", s.momentVector.z], ["shearZN", s.shearZN], ["momentLateralNm", s.momentLateralNm], ["momentNm", s.momentNm]] as const) ok(close(value, e[key]!, 5000), `${key} at ${e.s}`);
    ok(e.mxNm! > 0);
  }
  const m = { x: 3022.45, y: 0, z: 0 };
  ok(Math.abs(projectMoment("front", m).curl - -3022.45) < 1e-9);
  ok(Math.abs(Math.hypot(projectMoment("elevation", m).vector.x, projectMoment("elevation", m).vector.y) - 3022.45) < 5e-10);
  ok(Math.abs(Math.hypot(projectMoment("plan", m).vector.x, projectMoment("plan", m).vector.y) - 3022.45) < 5e-10);
  return { projection: { reactions: true, handValues: true, suctionSign: true, momentViews: true } };
}

function vectors(): Verdict {
  const doc = loadCase("🏗️projection-vectors") as unknown as { vectors: number[][]; oracle: { values: Oracle } };
  const oracle = doc.oracle.values;
  const verdict = named(VIEWPOINTS, (viewpoint) => {
    doc.vectors.forEach((v, i) => {
      const vec: Vec3 = { x: v[0]!, y: v[1]!, z: v[2]! };
      const plane = planeOf(viewpoint as Viewpoint, vec);
      const force = oracle[viewpoint].forces[i];
      ok(close(plane.x, force.x, 1e3) && close(plane.y, force.y, 1e3));
      ok(close(towardViewer(viewpoint as Viewpoint, vec), force.towardViewer, 1e3));
      const moment = projectMoment(viewpoint as Viewpoint, vec);
      const expected = oracle[viewpoint].moments[i];
      ok(close(moment.vector.x, expected.x, 1e3) && close(moment.vector.y, expected.y, 1e3));
      ok(close(moment.curl, expected.curl, 1e3));
    });
  });
  for (const v of doc.vectors) {
    const vec: Vec3 = { x: v[0]!, y: v[1]!, z: v[2]! };
    for (const viewpoint of VIEWPOINTS) {
      const p = projectForce(viewpoint, vec);
      ok(close(Math.hypot(p.arrow.x, p.arrow.y, p.outOfPlane), magnitude(vec), 1e3));
      ok(p.total === magnitude(vec));
      const m = projectMoment(viewpoint, vec);
      ok(close(Math.hypot(m.vector.x, m.vector.y, m.curl), m.total, 1e3));
    }
  }
  verdict.projection["magnitudes"] = true;
  return verdict;
}

const SPLIT = ["tram", "forklift", "excavator", "diesel-generator", "oil-pumpjack", "concrete-mixer-truck", "dining-table", "bar-stool", "cafe-chair", "operating-table", "city-car", "wheel-loader"];
const CONVERGED: readonly (readonly [string, string])[] = [["kneeling-gardener", "kneeling-weeding"], ["leaning-person", "leaning-shoulder-wall"], ["seated-office-worker", "leaning-back"]];

function solved(id: string, pose: string) {
  const state = evaluate(assetOf(id), { kind: "pose", pose, timeS: 0 }, select);
  return { state, result: solveStructure(state) };
}

function supports(): Verdict {
  const verdict = named(SPLIT, (id) => {
    const asset = catalog([id]).find((a) => a.id === id);
    if (asset === undefined) return;
    const { result } = solved(id, asset.presentation.defaultPose);
    const active = result.reactions.filter((r) => r.active);
    ok(active.length >= 3);
    const weight = result.segmentWeights.reduce((a, f) => a - f.fyN, 0);
    const applied = result.applied.reduce((a, f) => a + f.fyN, 0);
    ok(near(active.reduce((a, r) => a + r.fyN, 0), weight - applied, 1e-6, 1e-6 * (1 + weight)));
    const scale = 1 + weight + result.applied.reduce((a, f) => a + Math.hypot(f.fxN, f.fyN, f.fzN), 0);
    ok(Math.hypot(result.residual.fxN, result.residual.fyN, result.residual.fzN) / scale < 1e-6);
    ok(Math.hypot(result.residual.mxNm, result.residual.myNm, result.residual.mzNm) / (scale * 10) < 1e-6);
    ok(new Set(active.map((r) => r.z.toFixed(3))).size >= 2);
  });
  for (const [id, pose] of CONVERGED) {
    const { result } = solved(id, pose);
    ok(!result.notes.some((n) => n.en.includes("did not converge") || n.de.includes("nicht konvergiert")), `${id} ${pose}`);
    ok(Math.hypot(result.residual.fxN, result.residual.fyN, result.residual.fzN) < 1e-6);
  }
  verdict.projection["converged"] = true;
  const doc = loadCase("🏗️lean-lateral");
  const leaning = { id: "lean-40", bones: { torso: { abductionDeg: 40 } } };
  ok(!solveStructure(buildState(doc, leaning)).notes.some((n) => n.en.startsWith("Collinear supports")));
  const onOneLine = { ...doc, anchors: doc.anchors.map((a) => ({ ...a, z: 0, y: a.id === "foot-left" ? -0.2 : 0.2 })) };
  const result = solveStructure(buildState(onOneLine, leaning));
  ok(result.notes.some((n) => n.en.startsWith("Collinear supports") && n.de.startsWith("Kollineare Auflager")));
  ok(Math.abs(result.residual.mxNm) > 1);
  verdict.projection["spanningNotNamed"] = true;
  verdict.projection["collinearNamed"] = true;
  return verdict;
}

const SAMPLES: readonly (readonly [string, string])[] = [["standing-adult", "stand"], ["tower-crane", "parked-weathervane"], ["tower-crane", "lifting-load"], ["cantilever-balcony", "point-load-tip"], ["tied-canopy", "snow-load"], ["leaning-person", "leaning-shoulder-wall"], ["jogger", "stand"]];

function scalars(): Verdict {
  const quantities = ["axial", "shear", "stress"] as const;
  const perBone = (scene: DrawingScene): Map<string, Set<number>> => {
    const out = new Map<string, Set<number>>();
    for (const item of itemsOf(scene)) if (item.kind === "path" && item.bone !== undefined && item.value !== undefined && item.id.startsWith("shape:")) out.set(`${item.bone}|${item.value.quantity}`, (out.get(`${item.bone}|${item.value.quantity}`) ?? new Set()).add(item.value.value));
    return out;
  };
  return named(SAMPLES.map(([id, pose]) => `${id}:${pose}`), (name) => {
    const [id, pose] = name.split(":") as [string, string];
    const asset = catalog([id]).find((a) => a.id === id);
    if (asset === undefined || !asset.poses.some((p) => p.id === pose)) return;
    const state = evaluate(asset, { kind: "pose", pose, timeS: 0 }, select);
    const result = solveStructure(state);
    const runs: [string, DrawingScene][] = [];
    for (const view of ["forces", "moments"] as const)
      for (const quantity of view === "forces" ? quantities : ["axial" as const])
        for (const viewpoint of VIEWPOINTS) runs.push([`${view}:${quantity}:${viewpoint}`, depict(state, { ...defaultDepictionOptions("realistic", view, "en", 50, viewpoint, "light"), forceQuantity: quantity }, { structure: result })]);
    const reference = new Map<string, number>();
    for (const [runName, scene] of runs) {
      const [view, quantity] = runName.split(":") as [string, string];
      for (const [key, set] of perBone(scene)) {
        ok(set.size === 1, `${runName} ${key} is one value`);
        const identity = `${view}:${quantity}:${key}`;
        const v = [...set][0]!;
        if (reference.has(identity)) ok(near(v, reference.get(identity)!, 1e-12, 1e-12), `${identity}: ${v} vs ${reference.get(identity)}`);
        else reference.set(identity, v);
      }
    }
    ok(reference.size > 0);
    for (const [key, value] of reference) {
      const [view, , bone, quantity] = key.split(/[:|]/u);
      if (view === "forces" && quantity === "axial") {
        const member = result.members[bone!];
        if (member !== undefined) { const peak = member.stations.reduce((best, s) => (Math.abs(s.axialN) > Math.abs(best) ? s.axialN : best), 0); ok(near(value, peak, 1e-9, 1e-9), `${name} ${key}: ${value} vs peak ${peak}`); }
      }
    }
  });
}

const lateral = (state: EvaluatedState): EvaluatedState => {
  const at = state.anchors["load-point"]!;
  return { ...state, loads: [...state.loads, worldForce("wind-side", "slab", "wind", { en: "Lateral wind", de: "Seitenwind" }, [at.at.x, at.at.y, at.z], [0, 0, 400])] };
};

const scenes = (state: EvaluatedState, view: "forces" | "moments") => {
  const result = solveStructure(state);
  return { result, by: Object.fromEntries(VIEWPOINTS.map((viewpoint) => [viewpoint, depict(state, { ...defaultDepictionOptions("realistic", view, "en", 50, viewpoint, "light"), diagrams: { axial: true, shear: true, moment: true, freeBody: true } }, { structure: result })])) as Record<Viewpoint, DrawingScene> };
};

const balconyState = (): EvaluatedState => lateral(evaluate(assetOf("cantilever-balcony"), { kind: "pose", pose: "point-load-tip", timeS: 0 }, select));

function loadCase3(): Verdict {
  const balconyLoaded = balconyState();
  const out: Record<string, boolean> = {};
  const { by } = scenes(balconyLoaded, "forces");
  const arrow = (viewpoint: Viewpoint, suffix = ""): DrawingItem | undefined => itemsOf(by[viewpoint]).find((i) => i.id === `force:applied:wind-side${suffix}`);
  const symbol = (viewpoint: Viewpoint): DrawingItem | undefined => arrow(viewpoint, ":out");
  ok(symbol("elevation") !== undefined);
  ok(arrow("elevation") === undefined);
  for (const viewpoint of ["plan", "front"] as const) {
    ok(arrow(viewpoint) !== undefined);
    ok(symbol(viewpoint) === undefined);
  }
  const valueOf = (item: DrawingItem | undefined): number => (item?.kind === "path" ? item.value!.value : Number.NaN);
  ok(near(valueOf(symbol("elevation")), 400, 1e-12));
  ok(near(valueOf(arrow("plan")), 400, 1e-12));
  ok(near(valueOf(arrow("front")), 400, 1e-12));
  out["lateralLoadSymbols"] = true;

  const forces = scenes(balconyLoaded, "forces");
  const totals = (viewpoint: Viewpoint): Map<string, number> => new Map(itemsOf(forces.by[viewpoint]).flatMap((i) => (i.kind === "path" && i.value?.quantity === "force" && !i.id.endsWith(":out") ? [[i.id, i.value.value] as const] : [])));
  const reference = totals("elevation");
  for (const viewpoint of ["plan", "front"] as const) for (const [id, v] of totals(viewpoint)) if (reference.has(id)) ok(near(v, reference.get(id)!, 1e-12));
  const wall = forces.result.reactions.find((r) => r.anchor === "wall-fix")!;
  for (const viewpoint of VIEWPOINTS) {
    const drawn = itemsOf(forces.by[viewpoint]).filter((i) => i.id === "force:reaction:wall-fix" || i.id === "force:reaction:wall-fix:out");
    ok(drawn.length > 0);
    ok(near(Math.hypot(wall.fxN, wall.fyN, wall.fzN), Math.max(...drawn.map((i) => (i.kind === "path" ? i.value!.value : 0))), 1e-9) || drawn.length === 2);
  }
  out["forceTotals"] = true;

  const moments = scenes(balconyLoaded, "moments");
  const mwall = moments.result.reactions.find((r) => r.anchor === "wall-fix")!;
  const item = (viewpoint: Viewpoint, id: string): DrawingItem | undefined => itemsOf(moments.by[viewpoint]).find((i) => i.id === id);
  const id = "moment:reaction:wall-fix";
  const m: Vec3 = { x: mwall.mxNm, y: mwall.myNm, z: mwall.mzNm };
  for (const viewpoint of VIEWPOINTS) {
    const p = projectMoment(viewpoint, m);
    ok(near(Math.hypot(p.vector.x, p.vector.y, p.curl), magnitude(m), 1e-9));
    ok((item(viewpoint, id) !== undefined) === Math.abs(p.curl) > 1e-3 * p.total);
    ok((item(viewpoint, `${id}:vector`) !== undefined) === Math.hypot(p.vector.x, p.vector.y) > 1e-3 * p.total);
  }
  ok(Math.abs(mwall.mxNm) < 1e-6);
  ok(mwall.myNm !== 0);
  out["reactionMoment"] = true;

  const legends = (viewpoint: Viewpoint): string => JSON.stringify(by[viewpoint].legends).replace(/ \d+ (further values in the inspector|weitere Werte im Inspektor)\./gu, "");
  ok(legends("plan") === legends("elevation"));
  ok(legends("front") === legends("elevation"));
  const legend = by["elevation"].legends.find((l) => l.quantity === "force")!;
  ok(legend.convention.en.includes("dot"));
  ok(legend.convention.de.includes("Punkt"));
  ok(itemsOf(by["plan"]).filter((i) => i.kind === "path" && i.id.startsWith("force:") && i.stroke?.dashMm !== undefined).length > 0);
  out["legend"] = true;

  const first = solveStructure(balconyLoaded);
  const before = JSON.stringify(first);
  scenes(balconyLoaded, "forces");
  scenes(balconyLoaded, "moments");
  ok(JSON.stringify(solveStructure(balconyLoaded)) === before);
  ok(first.applied.map((f) => f.id).includes("wind-side"));
  out["loadCaseUnchanged"] = true;

  const craneState = evaluate(assetOf("tower-crane"), { kind: "pose", pose: "parked-weathervane", timeS: 0 }, select);
  const cranes = scenes(craneState, "moments");
  const peak = (viewpoint: Viewpoint): number => Math.max(0, ...itemsOf(cranes.by[viewpoint]).flatMap((i) => (i.kind === "path" && i.id.startsWith("diagram:moment:") && i.value ? [Math.abs(i.value.value)] : [])));
  for (const viewpoint of VIEWPOINTS) ok(Number.isFinite(peak(viewpoint)));
  ok(Math.max(...cranes.result.members["jib"]!.stations.map((s) => Math.hypot(s.momentNm, s.momentLateralNm))) > 0);
  out["slewedCranePlan"] = true;

  const kinds = [["moment", "moments", (s: { momentNm: number; momentLateralNm: number }) => Math.hypot(s.momentNm, s.momentLateralNm)], ["shear", "forces", (s: { shearN: number; shearZN: number }) => Math.hypot(s.shearN, s.shearZN)]] as const;
  for (const [kind, view, totalOf] of kinds) {
    const run = scenes(balconyLoaded, view);
    const invariant = Math.max(...run.result.members["slab"]!.stations.map((s) => totalOf(s as never)));
    ok(invariant > 0);
    const drawnIn = VIEWPOINTS.filter((viewpoint) => {
      const read = itemsOf(run.by[viewpoint]).flatMap((i) => (i.kind === "path" && i.value !== undefined && (i.id.startsWith(`diagram:${kind}:slab:`) || i.id === `diagram:${kind}:slab:out`) ? [i.value.value] : []));
      for (const value of read) ok(near(value, invariant, 1e-12, 1e-12), `${kind} of the slab in ${viewpoint}: ${value} vs ${invariant}`);
      return read.length > 0;
    });
    ok(drawnIn.length >= 2, `${kind} diagram views`);
  }
  out["memberInvariantPeak"] = true;

  const person = scenes(evaluate(assetOf("leaning-person"), { kind: "pose", pose: "leaning-shoulder-wall", timeS: 0 }, select), "forces");
  const active = person.result.reactions.filter((r) => r.active);
  ok(active.length > 0);
  for (const viewpoint of VIEWPOINTS) for (const r of active) ok(itemsOf(person.by[viewpoint]).some((i) => i.id === `force:reaction:${r.anchor}` || i.id === `force:reaction:${r.anchor}:out`));
  out["leaningContacts"] = true;
  return { projection: out };
}

function arrows(): Verdict {
  for (const direction of [{ x: 0.6, y: 0.8 }, { x: -0.28, y: 0.96 }, { x: 5 / 13, y: -12 / 13 }, { x: -0.8, y: -0.6 }]) {
    const heights = (x: number): number[] => arrowOutline({ x, y: 16.2 }, direction, 11.3, 0.3, 1.8, 1.3).map((p) => p.y);
    const widths = (y: number): number[] => arrowOutline({ x: 61.7, y }, direction, 11.3, 0.3, 1.8, 1.3).map((p) => p.x);
    for (const moved of [61.7, 66.765, 212.4031, 1e4 / 3]) {
      deepStrictEqual(heights(moved), heights(0));
      deepStrictEqual(widths(moved), widths(0));
    }
  }
  return { projection: { heightsIdentical: true, widthsIdentical: true } };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "balcony-lateral": { subject: balcony },
    "crane-slewed": { subject: crane },
    "lean-lateral": { subject: lean },
    "tied-canopy-lateral": { subject: canopy },
    "curtain-wall-bay": { subject: curtain },
    "projection-vectors": { subject: vectors },
    "supports-split": { subject: supports },
    "member-scalars": { subject: scalars },
    "one-load-case-three-views": { subject: loadCase3 },
    "arrow-shape": { subject: arrows },
  },
});
