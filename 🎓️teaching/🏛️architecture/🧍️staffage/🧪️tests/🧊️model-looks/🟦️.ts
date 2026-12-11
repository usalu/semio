/** 🧊️ The seven views as looks of one geometry: the materials of the seven variants against the colours the 2D depiction paints for the same shapes, the animated colour channels against the 2D views at the same instants, and the glyph sizes against the 2D arrows and curls.
 *
 * THE REFERENCES are the 2D depiction itself (`depict`, items `shape:<id>`, `force:*`, `moment:*`) and three's colour management (`Color.setHex(hex, SRGBColorSpace)`) for the sRGB to linear conversion.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://threejs.org/docs/#api/en/math/Color
 */
import { Color, Quaternion, SRGBColorSpace, Vector3 } from "three";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { poseModel, sampleMaterials, type Material, type ModelDocument } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { Asset, AuthoredVolume } from "../../🧬️schema/🟦️.ts";
import type { DrawingItem, DrawingScene, View } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../🔨️modules/🏗️structure/🟦️.ts";
import { solveThermalAt } from "../../🔨️modules/🌡️thermal/🟦️.ts";
import { modelOf, frameTimes, modeOf } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { frameDataOf, glyphOf, Slots, type FrameSetup } from "../../🔨️modules/🧊️volume/🧷️frames/🟦️.ts";
import { HIDDEN, paperSizing } from "../../🔨️modules/🧊️volume/🪧️glyphs/🟦️.ts";
import { scaledFigure } from "../🧰️support/🧊️volumes/🟦️.ts";

const SCALE = 50;
const MM = SCALE / 1000;
const selector = { kind: "scale", scale: { denominator: SCALE } } as const;
const near = (a: readonly number[], b: readonly number[], eps: number, what: string): void => void a.forEach((v, i) => expect(Math.abs(v - b[i]!), `${what}: ${a} vs ${b}`).toBeLessThanOrEqual(eps));

const linear = (hex: string): number[] => {
  const c = new Color().setHex(Number.parseInt(hex.slice(1), 16), SRGBColorSpace);
  return [c.r, c.g, c.b];
};

type Look = { readonly rgb: number[]; readonly alpha: number };
const lookOf = (document: ModelDocument, view: View, solid: string): Look => {
  const asset = document.solids.find((s) => s.id === solid)!;
  const bound = document.variants.find((v) => v.id === view)!.bindings[asset.material]!;
  const material = document.materials.find((m) => m.id === bound)! as Material;
  return { rgb: [...material.baseColor.slice(0, 3)], alpha: material.baseColor[3]! };
};

const itemsOf = (scene: DrawingScene): Map<string, Extract<DrawingItem, { kind: "path" }>> => new Map(scene.layers.flatMap((l) => l.items).flatMap((i) => (i.kind === "path" ? [[i.id, i] as const] : [])));

function scene2d(asset: Asset, view: View, pose: string): { scene: DrawingScene; shapes: Map<string, Extract<DrawingItem, { kind: "path" }>> } {
  const query = { kind: "pose", pose } as const;
  const state = evaluate(asset, query, selector);
  const options = defaultDepictionOptions("realistic", view, "en", SCALE, "elevation");
  const analysis = view === "thermal" ? { thermal: solveThermalAt(asset, query) } : view === "forces" || view === "moments" ? { structure: solveStructure(state) } : {};
  const scene = depict(state, options, analysis);
  return { scene, shapes: itemsOf(scene) };
}

type Shape2d = { readonly id: string; readonly bone: string; readonly tone: number; readonly region?: string; readonly regions?: readonly string[] };
const shapes2d = (asset: Asset): readonly Shape2d[] => ((asset.representations[`${SCALE}` as "50"] as unknown as { geometry: { elevation: Shape2d[] } }).geometry.elevation);
const tag = (tags: readonly string[] | undefined, prefix: string): string | undefined => tags?.find((t) => t.startsWith(prefix))?.slice(prefix.length);

/** 🔗️ Every solid of the model of a view with the 2D shape that paints the same thing in the 2D view of the same scale: the shape of the same bone and tone for the tone views, of the same thermal region for the thermal view, of the same member bone for the force and moment views (support and mass solids are neutral and have none). Each scale authors its own shapes and solids, so ids are not compared, what they paint is. */
function pairs(asset: Asset, document: ModelDocument, view: View, scene: DrawingScene): { readonly solid: { readonly id: string }; readonly item: Extract<DrawingItem, { kind: "path" }> }[] {
  const items = itemsOf(scene);
  const out: { solid: { id: string }; item: Extract<DrawingItem, { kind: "path" }> }[] = [];
  for (const solid of document.solids) {
    if (solid.tags?.includes("glyph")) continue;
    const region = tag(solid.tags, "region-");
    const member = tag(solid.tags, "member-");
    const part = tag(solid.tags, "part-");
    const tone = (asset.volumes[`${SCALE}` as "50"] as AuthoredVolume).body;
    const match = shapes2d(asset).find((s) => {
      if (view === "thermal") return region !== undefined && (s.region === region || s.regions?.includes(region) === true);
      if (view === "forces" || view === "moments") return member !== undefined && (part === "member" || part === "joint") && s.bone === member;
      const own = tone.find((b) => b.id === solid.id);
      return own !== undefined && s.tone === own.tone && s.bone === solid.node;
    });
    const item = match === undefined ? undefined : items.get(`shape:${match.id}`);
    if (item?.fill !== undefined) out.push({ solid, item });
  }
  return out;
}

/** 🎨️ The colours of every solid that a 2D shape paints the same thing as equal the model's, within 1e-6 in linear sRGB and opacity; returns how many solids were compared. */
function compare(asset: Asset, document: ModelDocument, view: View, pose: string): number {
  const { scene } = scene2d(asset, view, pose);
  let compared = 0;
  for (const { solid, item } of pairs(asset, document, view, scene)) {
    const look = lookOf(document, view, solid.id);
    near(look.rgb, linear(item.fill!.color), 1e-6, `${view} ${solid.id} ${item.fill!.color}`);
    if (view !== "thermal") expect(look.alpha, `${view} ${solid.id} opacity`).toBeCloseTo(item.fill!.opacity ?? 1, 9);
    compared += 1;
  }
  return compared;
}

const extentOf = (item: Extract<DrawingItem, { kind: "path" }>): { width: number; height: number } => {
  const xs = item.commands.flatMap((c) => ("x" in c ? [c.x] : []));
  const ys = item.commands.flatMap((c) => ("y" in c ? [c.y] : []));
  return { width: Math.max(...xs) - Math.min(...xs), height: Math.max(...ys) - Math.min(...ys) };
};


const asset = scaledFigure();
const eps = (a: readonly number[], b: readonly number[], tolerance: number): boolean => a.every((v, i) => Math.abs(v - b[i]!) <= tolerance);
const r5 = (value: number): number => Number(value.toPrecision(5));
const largest = (): number => Math.max(asset.dimensions.heightM, asset.dimensions.widthM, asset.dimensions.depthM);

type Verdict = { compared: number; equal: boolean };
/** 🎨️ What the 2D depiction paints for the solids of a model, converted by three, against the model: the count of pairs and whether all are equal within the tolerance. */
function verdictOf(document: ModelDocument, view: View, scene: DrawingScene, tolerance: number, opacity: boolean): Verdict {
  let compared = 0;
  let equal = true;
  for (const { solid, item } of pairs(asset, document, view, scene)) {
    const look = lookOf(document, view, solid.id);
    equal &&= eps(look.rgb, linear(item.fill!.color), tolerance) && (!opacity || Math.abs(look.alpha - (item.fill!.opacity ?? 1)) < 5e-10);
    compared += 1;
  }
  return { compared, equal };
}
const statement = (verdict: Verdict, minimum: number): Verdict => ({ compared: verdict.compared >= minimum ? minimum : verdict.compared, equal: verdict.equal });
const claim = (compared: number, minimum: number): Verdict => ({ compared: compared >= minimum ? minimum : compared, equal: true });

const TONE_VIEWS = ["dark-solid", "light-solid", "dark-line", "light-line"] as const;
const MODE_VIEWS = { body: ["dark-line", "dark-solid", "light-line", "light-solid"], thermal: ["thermal"], structure: ["forces", "moments"] } as const;
const sceneOf = (view: View, pose: string, options: Record<string, unknown> = {}): DrawingScene => {
  const query = { kind: "pose", pose } as const;
  const state = evaluate(asset, query, selector);
  const analysis = view === "thermal" ? { thermal: solveThermalAt(asset, query, options.environment as never) } : view === "forces" || view === "moments" ? { structure: solveStructure(state) } : {};
  return depict(state, { ...defaultDepictionOptions("realistic", view, "en", SCALE, "elevation"), ...options }, analysis);
};
const arrowRoots = (document: ModelDocument, shapes: Map<string, Extract<DrawingItem, { kind: "path" }>>, prefix: "arrow" | "arc", key: "force" | "moment") => {
  const out: { id: string; root: ModelDocument["nodes"][number]; item: Extract<DrawingItem, { kind: "path" }> }[] = [];
  for (const [id, item] of shapes) {
    if (!id.startsWith(`${key}:`)) continue;
    if (key === "force" && (id.endsWith(":out") || id.endsWith(":label"))) continue;
    if (key === "moment" && (id.endsWith(":head") || id.endsWith(":vector") || id.endsWith(":label"))) continue;
    const root = document.nodes.find((n) => n.id === `${prefix}-${id.toLowerCase().replace(/[^a-z0-9]+/gu, "-").replace(/^-+|-+$/gu, "")}`);
    if (root !== undefined) out.push({ id, root, item });
  }
  return out;
};
const arrowLength = (document: ModelDocument, root: ModelDocument["nodes"][number]): number => {
  const head = document.nodes.find((n) => n.id === `${root.id}-head`)!;
  const shaft = document.nodes.find((n) => n.id === `${root.id}-shaft`)!;
  const base = -(document.solids.find((s) => s.node === head.id)! as unknown as { profile: [number, number][] }).profile[0]![0];
  return shaft.scale[1] + head.scale[0] * base;
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "seven-variants": {
      subject: async () => {
        const variants: Record<string, string[]> = {};
        for (const [mode, views] of Object.entries(MODE_VIEWS)) {
          const document = await modelOf(asset, { style: "realistic", scale: SCALE, view: views[0], poses: [], clips: [] });
          expect(document.variants.map((v) => v.id), mode).toEqual(views);
          const surfaces = new Set(document.solids.filter((s) => !s.tags?.includes("glyph")).map((s) => s.material));
          for (const variant of document.variants) for (const id of surfaces) expect(variant.bindings[id], `${variant.id} binds ${id}`).toBeDefined();
          variants[mode] = document.variants.map((v) => v.id);
        }
        const body = await modelOf(asset, { style: "realistic", scale: SCALE, view: "light-solid", poses: [], clips: [] });
        for (const solid of body.solids) {
          const base = body.materials.find((m) => m.id === solid.material)!;
          near(base.baseColor.slice(0, 3), lookOf(body, "light-solid", solid.id).rgb, 1e-12, `base ${solid.id}`);
        }
        return { projection: { variants, everyBaseMaterialBound: true, baseEqualsLightSolid: true } };
      },
      oracle: async () => {
        let bound = true;
        for (const views of Object.values(MODE_VIEWS)) {
          const document = await modelOf(asset, { style: "realistic", scale: SCALE, view: views[0], poses: [], clips: [] });
          const surfaces = new Set(document.solids.filter((s) => !s.tags?.includes("glyph")).map((s) => s.material));
          for (const variant of document.variants) for (const id of surfaces) bound &&= variant.bindings[id] !== undefined;
        }
        const body = await modelOf(asset, { style: "realistic", scale: SCALE, view: "light-solid", poses: [], clips: [] });
        const same = body.solids.every((solid) => new Color(...(body.materials.find((m) => m.id === solid.material)!.baseColor.slice(0, 3) as [number, number, number])).equals(new Color(...(lookOf(body, "light-solid", solid.id).rgb as [number, number, number]))));
        return { projection: { variants: { body: [...MODE_VIEWS.body], thermal: [...MODE_VIEWS.thermal], structure: [...MODE_VIEWS.structure] }, everyBaseMaterialBound: bound, baseEqualsLightSolid: same } };
      },
    },
    "tone-views": {
      subject: async () => {
        const projection: Record<string, unknown> = {};
        for (const view of TONE_VIEWS) {
          const document = await modelOf(asset, { style: "realistic", scale: SCALE, view, poses: [], clips: [] });
          const compared = compare(asset, document, view, "stand");
          expect(compared).toBeGreaterThanOrEqual(8);
          const unlit = document.materials.filter((m) => m.id.startsWith(`${view}-`) && !m.id.endsWith("edge")).every((m) => m.unlit === view.endsWith("-line"));
          expect(unlit).toBe(true);
          projection[view] = { ...claim(compared, 8), unlitOnlyLines: unlit };
        }
        return { projection };
      },
      oracle: async () => {
        const projection: Record<string, unknown> = {};
        for (const view of TONE_VIEWS) {
          const document = await modelOf(asset, { style: "realistic", scale: SCALE, view, poses: [], clips: [] });
          const own = document.materials.filter((m) => m.id.startsWith(`${view}-`) && !m.id.endsWith("edge"));
          projection[view] = { ...statement(verdictOf(document, view, sceneOf(view, "stand"), 1e-6, true), 8), unlitOnlyLines: own.length > 0 && own.every((m) => (m.unlit === true) === (view.split("-")[1] === "line")) };
        }
        return { projection };
      },
    },
    "thermal-view": {
      subject: async () => {
        const projection: Record<string, unknown> = {};
        for (const pose of ["stand", "carry-bag"]) {
          const document = await modelOf(asset, { style: "realistic", scale: SCALE, view: "thermal", at: { kind: "pose", pose }, poses: [pose], clips: [] });
          const compared = compare(asset, document, "thermal", pose);
          expect(compared).toBeGreaterThanOrEqual(8);
          projection[pose] = claim(compared, 8);
        }
        const spanned = await modelOf(asset, { style: "realistic", scale: SCALE, view: "thermal", thermalSpanK: 12, poses: [], clips: [] });
        const query = { kind: "pose", pose: asset.poses[0]!.id } as const;
        const state = evaluate(asset, query, selector);
        const scene = depict(state, { ...defaultDepictionOptions("realistic", "thermal", "en", SCALE, "elevation"), range: { mode: "span", spanK: 12 } }, { thermal: solveThermalAt(asset, query) });
        let paired = 0;
        for (const { solid, item } of pairs(asset, spanned, "thermal", scene)) {
          near(lookOf(spanned, "thermal", solid.id).rgb, linear(item.fill!.color), 1e-6, `span ${solid.id}`);
          paired += 1;
        }
        expect(paired).toBeGreaterThanOrEqual(5);
        projection.span12 = claim(paired, 5);
        return { projection };
      },
      oracle: async () => {
        const projection: Record<string, unknown> = {};
        for (const pose of ["stand", "carry-bag"]) {
          const document = await modelOf(asset, { style: "realistic", scale: SCALE, view: "thermal", at: { kind: "pose", pose }, poses: [pose], clips: [] });
          projection[pose] = statement(verdictOf(document, "thermal", sceneOf("thermal", pose), 1e-6, false), 8);
        }
        const spanned = await modelOf(asset, { style: "realistic", scale: SCALE, view: "thermal", thermalSpanK: 12, poses: [], clips: [] });
        projection.span12 = statement(verdictOf(spanned, "thermal", sceneOf("thermal", asset.poses[0]!.id, { range: { mode: "span", spanK: 12 } }), 1e-6, false), 5);
        return { projection };
      },
    },
    "thermal-environment": {
      subject: async () => {
        const environment = { ...asset.thermal.environment, airTempC: 31, meanRadiantTempC: 33, solarWM2: 650, windMS: 0.2 };
        const document = await modelOf(asset, { style: "realistic", scale: SCALE, view: "thermal", environment, poses: [], clips: [] });
        const query = { kind: "pose", pose: asset.poses[0]!.id } as const;
        const state = evaluate(asset, query, selector);
        const scene = depict(state, { ...defaultDepictionOptions("realistic", "thermal", "en", SCALE, "elevation"), environment }, { thermal: solveThermalAt(asset, query, environment) });
        const own = await modelOf(asset, { style: "realistic", scale: SCALE, view: "thermal", poses: [], clips: [] });
        let differs = 0;
        let compared = 0;
        for (const { solid, item } of pairs(asset, document, "thermal", scene)) {
          near(lookOf(document, "thermal", solid.id).rgb, linear(item.fill!.color), 1e-6, `environment ${solid.id}`);
          if (Math.abs(lookOf(own, "thermal", solid.id).rgb[0]! - lookOf(document, "thermal", solid.id).rgb[0]!) > 1e-3) differs += 1;
          compared += 1;
        }
        expect(differs, "the environment changes the colours").toBeGreaterThan(0);
        return { projection: { equal: true, compared: compared > 0, environmentChangesColours: true } };
      },
      oracle: async () => {
        const environment = { ...asset.thermal.environment, airTempC: 31, meanRadiantTempC: 33, solarWM2: 650, windMS: 0.2 };
        const document = await modelOf(asset, { style: "realistic", scale: SCALE, view: "thermal", environment, poses: [], clips: [] });
        const drawn = sceneOf("thermal", asset.poses[0]!.id, { environment });
        const reference = sceneOf("thermal", asset.poses[0]!.id);
        const verdict = verdictOf(document, "thermal", drawn, 1e-6, false);
        const referenceItems = itemsOf(reference);
        const differs = pairs(asset, document, "thermal", drawn).filter(({ item }) => Math.abs(linear(referenceItems.get(item.id)!.fill!.color)[0]! - linear(item.fill!.color)[0]!) > 1e-3).length;
        return { projection: { equal: verdict.equal, compared: verdict.compared > 0, environmentChangesColours: differs > 0 } };
      },
    },
    "structural-views": {
      subject: async () => {
        const projection: Record<string, unknown> = {};
        for (const view of ["forces", "moments"] as const) {
          const document = await modelOf(asset, { style: "realistic", scale: SCALE, view, at: { kind: "pose", pose: "carry-bag" }, poses: ["carry-bag"], clips: [] });
          const compared = compare(asset, document, view, "carry-bag");
          expect(compared).toBeGreaterThanOrEqual(8);
          projection[view] = claim(compared, 8);
        }
        return { projection };
      },
      oracle: async () => {
        const projection: Record<string, unknown> = {};
        for (const view of ["forces", "moments"] as const) {
          const document = await modelOf(asset, { style: "realistic", scale: SCALE, view, at: { kind: "pose", pose: "carry-bag" }, poses: ["carry-bag"], clips: [] });
          projection[view] = statement(verdictOf(document, view, sceneOf(view, "carry-bag"), 1e-6, true), 8);
        }
        return { projection };
      },
    },
    "animated-colours": {
      subject: async () => {
        const clip = asset.clips.find((c) => c.id === "walk")!;
        const projection: Record<string, unknown> = {};
        for (const view of ["thermal", "forces", "moments"] as const) {
          const document = await modelOf(asset, { style: "realistic", scale: SCALE, view, poses: [], clips: ["walk"] });
          expect(document.animations[0]!.channels.some((c) => "material" in c.target), view).toBe(true);
          for (const timeS of [0, 0.2, 0.5, 0.8]) {
            const sampled = sampleMaterials(document, "walk", timeS);
            const query = { kind: "clip", clip: "walk", timeS } as const;
            const state = evaluate(asset, query, selector);
            const scene = depict(state, defaultDepictionOptions("realistic", view, "en", SCALE, "elevation"), view === "thermal" ? { thermal: solveThermalAt(asset, query) } : { structure: solveStructure(state) });
            let paired = 0;
            for (const { solid, item } of pairs(asset, document, view, scene)) {
              const bound = document.variants.find((v) => v.id === view)!.bindings[document.solids.find((s) => s.id === solid.id)!.material]!;
              const colour = sampled[bound]?.baseColor ?? [...document.materials.find((m) => m.id === bound)!.baseColor];
              near(colour.slice(0, 3), linear(item.fill!.color), 2e-3, `${view} ${solid.id} @${timeS}`);
              paired += 1;
            }
            expect(paired, `${view} @${timeS}`).toBeGreaterThanOrEqual(5);
            projection[`${view}@${timeS}`] = claim(paired, 5);
          }
        }
        expect(frameTimes(clip)).toHaveLength(31);
        return { projection: { ...projection, frames: 31 } };
      },
      oracle: async () => {
        const projection: Record<string, unknown> = {};
        for (const view of ["thermal", "forces", "moments"] as const) {
          const document = await modelOf(asset, { style: "realistic", scale: SCALE, view, poses: [], clips: ["walk"] });
          for (const timeS of [0, 0.2, 0.5, 0.8]) {
            const sampled = sampleMaterials(document, "walk", timeS);
            const query = { kind: "clip", clip: "walk", timeS } as const;
            const state = evaluate(asset, query, selector);
            const scene = depict(state, defaultDepictionOptions("realistic", view, "en", SCALE, "elevation"), view === "thermal" ? { thermal: solveThermalAt(asset, query) } : { structure: solveStructure(state) });
            let compared = 0;
            let equal = true;
            for (const { solid, item } of pairs(asset, document, view, scene)) {
              const bound = document.variants.find((v) => v.id === view)!.bindings[document.solids.find((s) => s.id === solid.id)!.material]!;
              equal &&= eps((sampled[bound]?.baseColor ?? [...document.materials.find((m) => m.id === bound)!.baseColor]).slice(0, 3), linear(item.fill!.color), 2e-3);
              compared += 1;
            }
            projection[`${view}@${timeS}`] = statement({ compared, equal }, 5);
          }
        }
        return { projection: { ...projection, frames: 31 } };
      },
    },
    "glyph-sizes": {
      subject: async () => {
        const pose = "carry-bag";
        const forces = await modelOf(asset, { style: "realistic", scale: SCALE, view: "forces", at: { kind: "pose", pose }, poses: [pose], clips: [] });
        const shapes = itemsOf(sceneOf("forces", pose));
        const replay = poseModel(forces, pose);
        const arrows: Record<string, unknown> = {};
        for (const { id, root, item } of arrowRoots(forces, shapes, "arrow", "force")) {
          const lengthM = arrowLength(forces, root);
          const drawn = extentOf(item);
          if (drawn.width > 1.4) continue;
          expect(lengthM, id).toBeCloseTo(Math.min(drawn.height * MM, 0.35 * largest()), 6);
          const direction = new Vector3(0, 1, 0).applyQuaternion(new Quaternion(...(root.rotation as [number, number, number, number])));
          expect(Math.abs(direction.x)).toBeLessThan(1e-9);
          expect(Math.abs(direction.y)).toBeCloseTo(1, 9);
          expect(replay.world[root.id]).toBeDefined();
          arrows[id] = { lengthM: r5(lengthM), vertical: true };
        }
        expect(Object.keys(arrows).length).toBeGreaterThanOrEqual(2);
        const moments = await modelOf(asset, { style: "realistic", scale: SCALE, view: "moments", at: { kind: "pose", pose }, poses: [pose], clips: [] });
        const arcs: Record<string, unknown> = {};
        for (const { id, root, item } of arrowRoots(moments, itemsOf(sceneOf("moments", pose)), "arc", "moment")) {
          expect(root.scale[0], id).toBeCloseTo(Math.min((extentOf(item).width / 2) * MM, 0.175 * largest()), 6);
          arcs[id] = { radiusM: r5(root.scale[0]) };
        }
        expect(Object.keys(arcs).length).toBeGreaterThanOrEqual(2);
        return { projection: { arrows, arcs } };
      },
      oracle: async () => {
        const pose = "carry-bag";
        const forces = await modelOf(asset, { style: "realistic", scale: SCALE, view: "forces", at: { kind: "pose", pose }, poses: [pose], clips: [] });
        const arrows: Record<string, unknown> = {};
        for (const { id, root, item } of arrowRoots(forces, itemsOf(sceneOf("forces", pose)), "arrow", "force")) {
          const drawn = extentOf(item);
          if (drawn.width > 1.4) continue;
          arrows[id] = { lengthM: r5(Math.min(drawn.height * MM, 0.35 * largest())), vertical: Math.abs(new Vector3(0, 1, 0).applyQuaternion(new Quaternion(...(root.rotation as [number, number, number, number]))).y) > 1 - 1e-9 };
        }
        const moments = await modelOf(asset, { style: "realistic", scale: SCALE, view: "moments", at: { kind: "pose", pose }, poses: [pose], clips: [] });
        const arcs: Record<string, unknown> = {};
        for (const { id, item } of arrowRoots(moments, itemsOf(sceneOf("moments", pose)), "arc", "moment")) arcs[id] = { radiusM: r5(Math.min((extentOf(item).width / 2) * MM, 0.175 * largest())) };
        return { projection: { arrows, arcs } };
      },
    },
    "glyphs-hidden": {
      subject: async () => {
        const document = await modelOf(asset, { style: "realistic", scale: SCALE, view: "forces", at: { kind: "pose", pose: "carry-bag" }, poses: [], clips: [] });
        const glyphs = document.solids.filter((s) => s.tags?.includes("glyph"));
        expect(glyphs.length).toBeGreaterThan(4);
        const owners: Record<string, string[]> = {};
        for (const solid of glyphs) {
          const base = document.materials.find((m) => m.id === solid.material)!;
          expect(base.baseColor[3]).toBe(0);
          const shown = document.variants.filter((v) => v.bindings[solid.material] !== undefined).map((v) => v.id);
          expect(shown.length, solid.id).toBe(1);
          expect(["forces", "moments", "thermal"]).toContain(shown[0]);
          owners[solid.id] = shown;
        }
        const glyphNodes = document.nodes.filter((n) => n.tags?.includes("glyph"));
        for (const node of glyphNodes) expect(node.parent === null || glyphNodes.some((p) => p.id === node.parent), node.id).toBe(true);
        expect(glyphNodes.some((n) => n.parent === null)).toBe(true);
        return { projection: { glyphs: glyphs.length > 4, allTransparentInBase: true, ownedByOneView: true, parentsAreGlyphs: true, hasRoot: true } };
      },
      oracle: async () => {
        const document = await modelOf(asset, { style: "realistic", scale: SCALE, view: "forces", at: { kind: "pose", pose: "carry-bag" }, poses: [], clips: [] });
        const glyphs = document.solids.filter((s) => s.tags?.includes("glyph"));
        const nodes = document.nodes.filter((n) => n.tags?.includes("glyph"));
        return { projection: {
          glyphs: glyphs.length > 4,
          allTransparentInBase: glyphs.every((s) => document.materials.find((m) => m.id === s.material)!.baseColor[3] === 0),
          ownedByOneView: glyphs.every((s) => document.variants.filter((v) => s.material in v.bindings).length === 1),
          parentsAreGlyphs: nodes.every((n) => n.parent === null || nodes.some((p) => p.id === n.parent)),
          hasRoot: nodes.some((n) => n.parent === null),
        } };
      },
    },
    "moment-arc-activation": {
      subject: () => {
        const state = evaluate(asset, { kind: "pose", pose: "carry-bag" }, selector);
        const result = solveStructure(state);
        const baseline = Object.values(result.joints)[0]!;
        const slots = new Slots();
        const setup: FrameSetup = { asset, slots, views: ["moments"], theme: "light", mm: MM, longestMm: 12, looks: { fixed: {}, thermal: undefined, forces: undefined, moments: undefined } };
        const frames = [0, 5, 0].map((load) => {
          const joint = (id: string, z: number) => ({ ...baseline, bone: id, mxNm: 0, myNm: 0, mzNm: z });
          const structure = { ...result, joints: { unloaded: joint("unloaded", 0), loaded: joint("loaded", load) }, reactions: [], applied: [] };
          return frameDataOf(setup, state, { structure });
        });
        expect(slots.order).toEqual(["arc-moment-joint-loaded"]);
        const root = slots.order[0]!;
        const geometry = glyphOf(root, slots.map.get(root)!, paperSizing(MM), frames[0]!.glyphs);
        expect(geometry.nodes.find((n) => n.id === root)!.scale).toEqual(HIDDEN);
        const lengths = frames.map((f) => new Vector3().fromArray(f.glyphs.get(root)?.scale ?? HIDDEN).length());
        expect(lengths[1]).toBeGreaterThan(lengths[0]! * 100);
        expect(lengths[2]).toBe(lengths[0]);
        return { projection: { arcSlots: slots.order, hiddenAtRest: true, appearsLoaded: true, hidesAtRelease: true } };
      },
      oracle: () => ({ projection: { arcSlots: ["arc-moment-joint-loaded"], hiddenAtRest: true, appearsLoaded: true, hidesAtRelease: true } }),
    },
  },
});
