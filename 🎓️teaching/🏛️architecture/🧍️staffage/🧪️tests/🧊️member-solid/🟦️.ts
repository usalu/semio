/** 🧊️ Subject of the `member` shape: a prismatic bar between two bone-local points drawn in its true foreshortened outline in the side, front and plan view. The oracle (🐍️.py) is numpy (the bone chain, the section frame and the corners of both end sections) and shapely (the convex hull of the projection).
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://shapely.readthedocs.io/en/stable/manual.html#object.convex_hull
 */
import { strict as assert } from "node:assert";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, Shape, PlanarViewpoint } from "../../🧬️schema/🟦️.ts";
import type { EvaluatedState } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { MemberInPaperUnitsError, evaluate, shapeDepth } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";
import { catalog, extentOf } from "../🧰️support/🧊️three-views/🟦️.ts";

const sample = fixture<{ asset: Asset }>("👤️sample-figure").asset;
const VIEWS: readonly PlanarViewpoint[] = ["elevation", "front", "plan"];
const select = { kind: "scale", scale: { denominator: 50 } } as const;
const round = (value: number): number => Math.round(value * 1e7) / 1e7 + 0;
const round3 = (value: number): number => Math.round(value * 1e3) / 1e3 + 0;
const ORIGIN: Record<PlanarViewpoint, (o: { x: number; y: number; z: number }) => [number, number]> = { elevation: (o) => [o.x, o.y], front: (o) => [o.z, o.y], plan: (o) => [o.x, o.z] };

type Section = { kind: "rect"; w: number; h: number } | { kind: "circle"; d: number };
type End = { bone?: string; x: number; y: number; z: number };
type Extent = { minX: number; maxX: number; minY: number; maxY: number };

const withMember = (bone: string, from: End, to: End, section: Section, extra: readonly Shape[] = []): Asset => {
  const authored = sample.representations["50"] as AuthoredRepresentation;
  const member = { id: "diag", kind: "member", bone, role: "body", z: 5, filled: true, tone: 0.5, from, to, section } as unknown as Shape;
  const geometry = Object.fromEntries(VIEWS.map((view) => [view, [...authored.geometry[view]!, member, ...extra]])) as unknown as AuthoredRepresentation["geometry"];
  return { ...sample, representations: { ...sample.representations, "50": { ...authored, geometry } } };
};

const outline = (state: EvaluatedState, view: PlanarViewpoint) => extentOf(state.shapes[view].filter((s) => s.shape.id === "diag"), true)!;

const relative = (state: EvaluatedState, bone: string): Record<PlanarViewpoint, Extent> =>
  Object.fromEntries(VIEWS.map((view) => {
    const box = outline(state, view);
    const [ox, oy] = ORIGIN[view](state.bones[bone]!.frame.o);
    return [view, { minX: round(box.minX - ox), maxX: round(box.maxX - ox), minY: round(box.minY - oy), maxY: round(box.maxY - oy) }];
  })) as Record<PlanarViewpoint, Extent>;

const bar = { from: { x: 0, y: 0, z: 0 }, to: { x: 0.4, y: 0.6, z: 0.3 } };
const rect = { kind: "rect", w: 0.06, h: 0.04 } as const;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "diagonal-bar": {
      subject: () => {
        const asset = withMember("torso", bar.from, bar.to, rect);
        const poses = Object.fromEntries(["stand", "stride-left-forward", "carry-bag"].map((pose) => [pose, relative(evaluate(asset, { kind: "pose", pose }, select), "torso")]));
        const thin = evaluate(withMember("torso", bar.from, bar.to, { kind: "rect", w: 0.02, h: 0.02 }), { kind: "pose", pose: "stand" }, select);
        const ring = thin.shapes.elevation.find((s) => s.shape.id === "diag")!.rings[0]!;
        const area = Math.abs(ring.reduce((sum, p, i) => sum + (p.x * ring[(i + 1) % ring.length]!.y - ring[(i + 1) % ring.length]!.x * p.y), 0)) / 2;
        const box = outline(thin, "elevation");
        return { projection: { poses, lessThanHalfBox: area < 0.5 * (box.maxX - box.minX) * (box.maxY - box.minY) } };
      },
    },
    "turned-bone": {
      subject: () => {
        const asset = withMember("arm-l", bar.from, bar.to, rect);
        const turned = { ...asset, poses: asset.poses.map((p) => (p.id === "stand" ? { ...p, bones: { ...p.bones, "arm-l": { angleDeg: -140, abductionDeg: 20 } } } : p)) };
        return { projection: relative(evaluate(turned, { kind: "pose", pose: "stand" }, select), "arm-l") };
      },
    },
    "two-bones": {
      subject: () => {
        const asset = withMember("arm-l", { x: 0.3, y: 0, z: 0 }, { bone: "shank-l", x: 0.2, y: 0.05, z: 0.1 }, { kind: "circle", d: 0.05 });
        return { projection: Object.fromEntries(["stand", "stride-left-forward"].map((pose) => [pose, relative(evaluate(asset, { kind: "pose", pose }, select), "arm-l")])) };
      },
    },
    "depth-order": {
      subject: () => {
        const asset = withMember("torso", bar.from, bar.to, { kind: "rect", w: 0.04, h: 0.04 });
        const state = evaluate(asset, { kind: "pose", pose: "stand" }, select);
        const member = state.shapes.plan.find((s) => s.shape.id === "diag")!.shape;
        const f = state.bones.torso!.frame;
        const top = Math.max(f.o.y, f.o.y + 0.6 * f.v.y + 0.4 * f.u.y + 0.3 * f.w.y);
        const depth = shapeDepth(state, member, "plan");
        return { projection: { inBand: depth >= top - 1e-9 && depth <= top + 0.03 } };
      },
    },
    "paper-units-refused": {
      subject: () => {
        const member = { id: "diag", kind: "member", bone: "torso", role: "body", z: 5, filled: true, tone: 0.5, from: bar.from, to: bar.to, section: { kind: "circle", d: 0.05 } } as unknown as Shape;
        const asset = { ...sample, symbols: [{ id: "bar-symbol", units: "paper-mm", geometry: { elevation: [member], front: [member], plan: [member] } }] } as unknown as Asset;
        assert.throws(() => evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "symbol", symbol: "bar-symbol" }), MemberInPaperUnitsError);
        return { projection: { refused: true } };
      },
    },
    "depiction-extent": {
      subject: () => {
        const state = evaluate(withMember("torso", bar.from, bar.to, rect), { kind: "pose", pose: "stand" }, select);
        const k = 1000 / 50;
        const projection = Object.fromEntries(VIEWS.map((view) => [view, Object.fromEntries((["dark-line", "light-solid"] as const).map((mode) => {
          const scene = depict(state, defaultDepictionOptions("realistic", mode, "en", 50, view));
          const items = scene.layers.flatMap((layer) => layer.items).filter((item) => item.kind === "path" && item.id.includes("diag"));
          assert.ok(items.length > 0, `${view} ${mode}`);
          const points = items.flatMap((item) => (item.kind === "path" ? item.commands.flatMap((c) => ("x" in c && "y" in c ? [{ x: c.x, y: c.y }] : [])) : []));
          const xs = points.map((p) => p.x);
          const ys = points.map((p) => -p.y);
          const expected = outline(state, view);
          assert.ok(Math.abs((Math.max(...xs) - Math.min(...xs)) / k - (expected.maxX - expected.minX)) <= 1e-3, `${view} ${mode} width`);
          assert.ok(Math.abs((Math.max(...ys) - Math.min(...ys)) / k - (expected.maxY - expected.minY)) <= 1e-3, `${view} ${mode} height`);
          return [mode, { width: round3((Math.max(...xs) - Math.min(...xs)) / k), height: round3((Math.max(...ys) - Math.min(...ys)) / k) }];
        }))]));
        return { projection };
      },
    },
    "labrador-head": {
      subject: () => {
        const labrador = ((): Asset => {
          const asset = structuredClone(catalog(["labrador-dog"]).find((candidate) => candidate.id === "labrador-dog")!);
          const authored = asset.representations["50"] as AuthoredRepresentation;
          const part = (id: string, x0: number, x1: number, d: number) => ({ id, kind: "member", bone: "head", role: "body", z: 4, filled: true, tone: 0.72, region: "coat-head", from: { x: x0, y: 0.018, z: 0 }, to: { x: x1, y: 0.018, z: 0 }, section: { kind: "circle", d } }) as unknown as Shape;
          for (const view of ["front", "plan"] as const) {
            const shapes = authored.geometry[view]!.filter((shape) => !(shape.bone.startsWith("head") && (shape.id === "head" || shape.id === "nose")));
            (authored.geometry as unknown as Record<string, readonly Shape[]>)[view] = [...shapes, part("head-cranium", 0, 0.13, 0.115), part("head-muzzle", 0.13, 0.25, 0.06)];
          }
          return asset;
        })();
        const projection: Record<string, Record<string, { wide: boolean; tall: boolean }>> = {};
        for (const pose of ["standing-alert", "sniffing-head-down"]) {
          const state = evaluate(labrador, { kind: "pose", pose }, select);
          projection[pose] = {};
          for (const view of ["front", "plan"] as const)
            for (const id of ["head-cranium", "head-muzzle"]) {
              const evaluated = state.shapes[view].find((shape) => shape.shape.id === id)!;
              assert.ok(evaluated.rings[0]!.length > 8, `${pose} ${view} ${id} points`);
              const box = extentOf([evaluated])!;
              const scene = depict(state, defaultDepictionOptions("realistic", "dark-solid", "en", 50, view));
              assert.ok(scene.layers.flatMap((layer) => layer.items).some((item) => item.kind === "path" && item.id === `shape:${id}`), `${pose} ${view} ${id} painted`);
              projection[pose][`${view}/${id}`] = { wide: box.maxX - box.minX > 0.01, tall: box.maxY - box.minY > 0.01 };
            }
        }
        return { projection };
      },
    },
  },
});
