/** 🏠️ The house rules: the `building` block of category `houses` (storeys, cantilevers, flat roofs, the roof court, features, the terrain solids of every authored volume) the machine-readable layout of its storeys and stairs (`🗺️layout`) and the architectural drawing set of its authored representations; `building` is forbidden elsewhere, `drawings` is domain-neutral and checked for storey, facing and section plane wherever it appears.
 *
 * @see ../🟦️.ts — `validateAsset` appends these findings
 * @see ../../../🧬️schema/🟦️.ts — `Building`, `ArchitecturalDrawing`
 * @see ../../../🧪️tests/🏠️house-building/🟦️.ts — the vectors
 */
import { BUILDING_FEATURES, SCALE_DENOMINATORS, SITE_PLAN_ANNOTATIONS } from "../../../🧬️schema/🟦️.ts";
import type { ArchitecturalDrawing, Asset, AuthoredRepresentation, AuthoredVolume, DrawingText, Text, VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import { evaluateDrawing } from "../../🧮️evaluation/🟦️.ts";
import type { EvaluatedState } from "../../🔗️contracts/🟦️.ts";
import { sectionFrame, turnAboutVertical } from "../../🎨️depiction/🔭️views/🟦️.ts";
import { restBounds } from "../../🧊️volume/📦️bounds/🟦️.ts";
import type { Issue } from "../🟦️.ts";
import { layoutIssues } from "./🗺️layout/🟦️.ts";

/** 🏷️ The ids of the issue codes of this module, in rule order. */
export const HOUSE_CODES = ["building-forbidden", "house-building-required", "house-tag-missing", "house-storeys", "house-storey-unknown", "house-cantilever-span", "house-roof-flat", "house-court", "house-feature-unknown", "house-terrain-solid-unknown", "house-drawings", "drawing-section-plane-outside", "drawing-section-angle", "drawing-storey-unknown", "drawing-facing-invalid"] as const;

/** 📉️ The largest fall of a roof drawn as flat (2 %). */
export const ROOF_FALL_MAX = 0.02;

/** 🧱️ The largest cantilever span of a house in metres. */
export const CANTILEVER_SPAN_MAX_M = 10;

const SECTION_TOLERANCE_M = 1e-3;
const SHORT_EDGE_M = 0.05;
const VERTICAL_SLOPE = 20;
const ELEVATION_FACES: readonly [string, "forward" | "reverse"][] = [["elevation", "forward"], ["elevation", "reverse"], ["front", "forward"], ["front", "reverse"]];

const text = (en: string, de: string): Text => ({ en, de });

function tokens(id: string): readonly string[] {
  return id.split("-");
}

function isRoof(solid: VolumeSolid): boolean {
  return solid.role === "body" && (tokens(solid.material).includes("roof") || tokens(solid.id).includes("roof"));
}

function tiltOf(solid: VolumeSolid): number {
  const rotation = solid.transform?.rotation;
  if (rotation === undefined) return 0;
  const [x, , z] = rotation;
  const ny = Math.min(1, Math.max(-1, 1 - 2 * (x * x + z * z)));
  return Math.tan(Math.acos(Math.abs(ny)));
}

function profileFall(profile: readonly (readonly [number, number])[], vertical: 0 | 1): number {
  let worst = 0;
  for (let i = 0; i < profile.length; i++) {
    const a = profile[i]!;
    const b = profile[(i + 1) % profile.length]!;
    const rise = Math.abs(b[vertical] - a[vertical]);
    const run = Math.abs(b[1 - vertical] - a[1 - vertical]);
    if (Math.hypot(rise, run) < SHORT_EDGE_M) continue;
    const slope = run === 0 ? Infinity : rise / run;
    if (slope > ROOF_FALL_MAX && slope < VERTICAL_SLOPE) worst = Math.max(worst, slope);
  }
  return worst;
}

/** 📉️ The steepest fall of a roof solid as a tangent (0 for a flat one): the tilt of its transform, the sloped edges of an extruded profile, the up-facing triangles of a polyhedron; an ellipsoid or a capsule is curved and never flat. */
export function roofFall(solid: VolumeSolid): number {
  const tilt = tiltOf(solid);
  switch (solid.kind) {
    case "box": return tilt;
    case "extrude": return Math.max(tilt, solid.plane === "xy" ? profileFall(solid.profile, 1) : solid.plane === "yz" ? profileFall(solid.profile, 0) : 0);
    case "polyhedron": {
      let worst = tilt;
      for (const [i, j, k] of solid.triangles) {
        const p = solid.vertices[i]!;
        const q = solid.vertices[j]!;
        const r = solid.vertices[k]!;
        const a = [q[0] - p[0], q[1] - p[1], q[2] - p[2]] as const;
        const b = [r[0] - p[0], r[1] - p[1], r[2] - p[2]] as const;
        const n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] as const;
        const length = Math.hypot(...n);
        if (length < 1e-12) continue;
        const ny = Math.abs(n[1]) / length;
        if (ny > 0.05) worst = Math.max(worst, Math.hypot(n[0], n[2]) / Math.abs(n[1]));
      }
      return worst;
    }
    case "ellipsoid":
    case "capsule": return Infinity;
    default: return 0;
  }
}

type Box = { readonly minX: number; readonly maxX: number; readonly minY: number; readonly maxY: number };

function boundsOf(state: EvaluatedState | undefined, viewpoint: "plan" | "elevation"): Box | undefined {
  const points = (state?.shapes[viewpoint] ?? []).filter((shape) => shape.shape.role !== "ground").flatMap((shape) => shape.rings.flat());
  if (points.length === 0) return undefined;
  const xs = points.map((point) => point.x);
  const ys = points.map((point) => point.y);
  return { minX: Math.min(...xs), maxX: Math.max(...xs), minY: Math.min(...ys), maxY: Math.max(...ys) };
}

function drawingIssues(asset: Asset, representation: AuthoredRepresentation, path: string, add: (path: string, code: string, en: string, de: string, data?: Issue["data"]) => void): void {
  const drawings = representation.drawings ?? [];
  const storeys = new Set(asset.building?.storeys.map((storey) => storey.id) ?? []);
  const ids = new Set<string>();
  let plan: Box | undefined;
  let elevation: Box | undefined;
  try {
    const state = evaluateDrawing(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: representation.denominator } });
    plan = boundsOf(state, "plan");
    elevation = boundsOf(state, "elevation");
  } catch {
    plan = undefined;
    elevation = undefined;
  }
  drawings.forEach((drawing: ArchitecturalDrawing, index) => {
    const here = `${path}.drawings[${index}]`;
    if (ids.has(drawing.id)) add(`${here}.id`, "duplicate-id", `Drawing id "${drawing.id}" is used more than once in ${path}.drawings.`, `Zeichnungs-Id "${drawing.id}" wird in ${path}.drawings mehrfach verwendet.`);
    ids.add(drawing.id);
    if (drawing.viewpoint === "plan" && drawing.facing === "reverse") add(`${here}.facing`, "drawing-facing-invalid", `Drawing "${drawing.id}" is a plan seen in reverse; a plan allows facing "forward" only.`, `Zeichnung "${drawing.id}" ist ein Grundriss mit Blick "reverse"; ein Grundriss erlaubt nur "forward".`);
    if (drawing.storey !== undefined && asset.building !== undefined && !storeys.has(drawing.storey)) add(`${here}.storey`, "drawing-storey-unknown", `Drawing "${drawing.id}" names the storey "${drawing.storey}", which the building does not have.`, `Zeichnung "${drawing.id}" nennt das Geschoss "${drawing.storey}", das das Gebäude nicht hat.`);
    const shapeIds = new Set<string>();
    drawing.geometry.forEach((shape, at) => {
      if (shapeIds.has(shape.id)) add(`${here}.geometry[${at}].id`, "duplicate-id", `Shape id "${shape.id}" is used more than once in drawing "${drawing.id}".`, `Form-Id "${shape.id}" wird in der Zeichnung "${drawing.id}" mehrfach verwendet.`);
      shapeIds.add(shape.id);
      if (shape.kind !== "text" && shape.mask === true && (!shape.filled || shape.hatch !== undefined || shape.cut === true)) add(`${here}.geometry[${at}].mask`, "shape-mask", `Mask "${shape.id}" of drawing "${drawing.id}" must be filled and carries neither hatch nor cut.`, `Die Maske "${shape.id}" der Zeichnung "${drawing.id}" muss gefüllt sein und trägt weder Schraffur noch Schnitt.`);
      if (shape.kind !== "text") return;
      const bad = (field: string, en: string, de: string): void => add(`${here}.geometry[${at}].${field}`, "house-drawings", `Text "${shape.id}" of drawing "${drawing.id}" ${en}.`, `Text "${shape.id}" der Zeichnung "${drawing.id}" ${de}.`);
      if (!Number.isFinite(shape.x) || !Number.isFinite(shape.y)) bad("x", "has no finite anchor", "hat keinen endlichen Ankerpunkt");
      if (shape.text.en.trim() === "" || shape.text.de.trim() === "") bad("text", "is empty in English or German", "ist auf Englisch oder Deutsch leer");
      if (shape.sizeMm !== undefined && !(shape.sizeMm > 0)) bad("sizeMm", "has a size that is not positive", "hat eine nicht positive Grösse");
      if (shape.rotationDeg !== undefined && !(shape.rotationDeg > -90 && shape.rotationDeg <= 90)) bad("rotationDeg", `is turned by ${shape.rotationDeg} degrees; dimension text is readable from the bottom or the right, so the angle lies in (-90, 90]`, `ist um ${shape.rotationDeg} Grad gedreht; Masstext ist von unten oder von rechts lesbar, der Winkel liegt daher in (-90, 90]`);
    });
    if (drawing.section === undefined) return;
    const plane = drawing.section.plane;
    const angleDeg = drawing.section.angleDeg;
    if (angleDeg !== undefined && (drawing.viewpoint === "plan" || !(angleDeg > -90 && angleDeg < 90)))
      add(`${here}.section.angleDeg`, "drawing-section-angle", `Drawing "${drawing.id}" turns its cut plane by ${angleDeg} degrees; only a vertical section (viewpoint "elevation" or "front") is turned about the vertical axis, by an angle in (-90, 90).`, `Zeichnung "${drawing.id}" dreht ihre Schnittebene um ${angleDeg} Grad; nur ein senkrechter Schnitt (Blickrichtung "elevation" oder "front") wird um die senkrechte Achse gedreht, um einen Winkel in (-90, 90).`, { angleDeg });
    const range = drawing.viewpoint === "plan" ? elevation && [elevation.minY, elevation.maxY] : plan && planeRange(drawing.viewpoint, angleDeg ?? 0, [plan.minY, plan.maxY], [plan.minX, plan.maxX]);
    if (range !== undefined && (plane < range[0]! - SECTION_TOLERANCE_M || plane > range[1]! + SECTION_TOLERANCE_M))
      add(`${here}.section.plane`, "drawing-section-plane-outside", `Drawing "${drawing.id}" cuts at ${plane} m, outside the body, which spans ${range[0]!.toFixed(3)} to ${range[1]!.toFixed(3)} m along that axis.`, `Zeichnung "${drawing.id}" schneidet bei ${plane} m, ausserhalb des Körpers, der entlang dieser Achse von ${range[0]!.toFixed(3)} bis ${range[1]!.toFixed(3)} m reicht.`, { plane, from: range[0]!, to: range[1]! });
  });
}

const CANTILEVER_TOLERANCE_M = 1e-3;

/** 🏗️ The members of the cantilevers of a house at 1:500 as the volume knows them: the extruded and box solids of the body on a cantilever bone (a bone named like a cantilever of the building or with the token `cantilever` or `overhang`), the structure solids that idealise such a bone as `member` (their own or a reference `of` a body solid). */
export function cantileverSolids(asset: Asset): readonly VolumeSolid[] {
  const volume = asset.volumes?.["500"];
  if (volume === undefined || volume.status !== "authored") return [];
  const bones = new Set<string>([...(asset.building?.cantilevers ?? []).map((cantilever) => cantilever.id), ...asset.rig.bones.map((bone) => bone.id).filter((id) => tokens(id).some((token) => token === "cantilever" || token === "overhang"))]);
  const body = new Map(volume.body.map((solid) => [solid.id, solid] as const));
  const found = new Map<string, VolumeSolid>();
  for (const solid of volume.body) if (bones.has(solid.bone)) found.set(solid.id, solid);
  for (const item of volume.structure) {
    if (!bones.has(item.member) || item.part !== "member") continue;
    const solid = "of" in item ? body.get(item.of) : (item as VolumeSolid);
    if (solid !== undefined) found.set(solid.id, solid);
  }
  return [...found.values()].filter((solid) => solid.kind === "extrude" || solid.kind === "box");
}

/** 📐️ The stretch a box spanning `left` (world z) and `ahead` (world x) covers along the axis the plane of a vertical section is measured on: world z for an `elevation` section and world x for a `front` section at 0°, the axis turned with the plane by `angleDeg` otherwise ((−sin, cos) and (cos, sin) in (x, z)), where the stretch is that of the four corners. */
export function planeRange(viewpoint: "elevation" | "front", angleDeg: number, left: readonly [number, number], ahead: readonly [number, number]): readonly [number, number] {
  if (angleDeg === 0) return viewpoint === "elevation" ? left : ahead;
  const { yawDeg } = sectionFrame(viewpoint, 0, angleDeg);
  const sign = viewpoint === "elevation" ? -1 : 1;
  const along = ahead.flatMap((x) => left.map((z) => sign * turnAboutVertical(yawDeg, x, z)[0]));
  return [Math.min(...along), Math.max(...along)];
}

/** ✂️ Whether the plane of a section runs through a member of a cantilever of the house at 1:500: the plane of a `elevation` section is a world z, that of a `front` section a world x (the planar views name them `left` and `ahead`), and it must lie within 1 mm of the rest bounds of one cantilever solid; the plane of a turned section (`angleDeg`) is measured along its turned axis against the corners of those bounds ({@link planeRange}). */
export function sectionThroughCantilever(asset: Asset, drawing: ArchitecturalDrawing): boolean {
  if (drawing.section === undefined || (drawing.viewpoint !== "elevation" && drawing.viewpoint !== "front")) return false;
  const { plane, angleDeg } = drawing.section;
  const viewpoint = drawing.viewpoint;
  return cantileverSolids(asset).some((solid) => {
    const bounds = restBounds(asset, [solid], 500);
    if (bounds === null) return false;
    const [low, high] = planeRange(viewpoint, angleDeg ?? 0, [bounds.min[0], bounds.max[0]], [bounds.min[2], bounds.max[2]]);
    return plane >= low - CANTILEVER_TOLERANCE_M && plane <= high + CANTILEVER_TOLERANCE_M;
  });
}

const NORTH_ARROW_SHAPE = /(^|-)north-(arrow|needle)(-|$)/;
const LEVEL_EN = /^[±+−-]\d+\.\d{2}$/;
const LEVEL_DE = /^[±+−-]\d+,\d{2}$/;

function textsOf(drawing: ArchitecturalDrawing): readonly DrawingText[] {
  return drawing.geometry.filter((shape): shape is DrawingText => shape.kind === "text");
}

/** 🧭️ Which annotations of {@link SITE_PLAN_ANNOTATIONS} a site plan carries: the house title in both languages (ignoring case), a text `N` with a north arrow or needle shape, a signed level figure with a decimal point in English and a decimal comma in German. */
export function sitePlanAnnotations(drawing: ArchitecturalDrawing, title: Text): readonly (typeof SITE_PLAN_ANNOTATIONS)[number][] {
  const texts = textsOf(drawing);
  const found: (typeof SITE_PLAN_ANNOTATIONS)[number][] = [];
  if (texts.some((item) => item.text.en.toLowerCase() === title.en.toLowerCase() && item.text.de.toLowerCase() === title.de.toLowerCase())) found.push("name");
  if (texts.some((item) => item.text.en === "N" && item.text.de === "N") && drawing.geometry.some((shape) => shape.kind !== "text" && NORTH_ARROW_SHAPE.test(shape.id))) found.push("north-arrow");
  if (texts.some((item) => LEVEL_EN.test(item.text.en) && LEVEL_DE.test(item.text.de))) found.push("levels");
  return found;
}

type Required = { readonly key: string; readonly name: string; readonly de: string; readonly met: (drawing: ArchitecturalDrawing) => boolean };

function requiredDrawings(asset: Asset, denominator: number, drawings: readonly ArchitecturalDrawing[]): readonly Required[] {
  const isSite = (drawing: ArchitecturalDrawing): boolean => drawing.kind === "site-plan" && drawing.viewpoint === "plan" && drawing.facing === "forward";
  const floorPlans: Required[] = (asset.building?.storeys ?? []).map((storey) => ({ key: `floor-plan:${storey.id}`, name: `floor plan of storey "${storey.id}"`, de: `Grundriss des Geschosses "${storey.id}"`, met: (drawing) => drawing.kind === "floor-plan" && drawing.facing === "forward" && drawing.storey === storey.id }));
  const elevations: Required[] = ELEVATION_FACES.map(([viewpoint, facing]) => ({ key: `elevation:${viewpoint}:${facing}`, name: `elevation ${viewpoint} ${facing}`, de: `Ansicht ${viewpoint} ${facing}`, met: (drawing) => drawing.kind === "elevation" && drawing.viewpoint === viewpoint && drawing.facing === facing }));
  if (denominator === 500) {
    const enforced = drawings.some((drawing) => drawing.kind === "section") && cantileverSolids(asset).length > 0;
    const cantilever: Required[] = enforced ? [{ key: "section-cantilever", name: "section through the cantilever (the plane runs through a cantilever member)", de: "den Schnitt durch die Auskragung (die Schnittebene verläuft durch ein Auskragungsbauteil)", met: (drawing) => drawing.kind === "section" && sectionThroughCantilever(asset, drawing) }] : [];
    const annotated: Required[] = drawings.some(isSite) ? [
      { key: "site-plan-name", name: "house name (both languages) on the site plan", de: "den Hausnamen (in beiden Sprachen) im Lageplan", met: (drawing) => isSite(drawing) && sitePlanAnnotations(drawing, asset.title).includes("name") },
      { key: "site-plan-north-arrow", name: "north arrow on the site plan", de: "den Nordpfeil im Lageplan", met: (drawing) => isSite(drawing) && sitePlanAnnotations(drawing, asset.title).includes("north-arrow") },
      { key: "site-plan-levels", name: "levels on the site plan", de: "die Höhenkoten im Lageplan", met: (drawing) => isSite(drawing) && sitePlanAnnotations(drawing, asset.title).includes("levels") },
    ] : [];
    return [
      { key: "site-plan", name: "site plan", de: "Lageplan", met: isSite },
      ...annotated,
      ...floorPlans,
      { key: "section", name: "section through the cantilever (with a section plane and cut shapes)", de: "den Schnitt durch die Auskragung (mit Schnittebene und Schnittformen)", met: (drawing) => drawing.kind === "section" && drawing.section !== undefined && drawing.geometry.some((shape) => (shape as { cut?: boolean }).cut === true) },
      ...cantilever,
      ...elevations,
    ];
  }
  return [
    ...floorPlans,
    { key: "roof-plan", name: "roof plan", de: "Dachaufsicht", met: (drawing) => drawing.kind === "roof-plan" && drawing.facing === "forward" },
    { key: "section:elevation", name: "longitudinal section (viewpoint elevation)", de: "Längsschnitt (Blickrichtung elevation)", met: (drawing) => drawing.kind === "section" && drawing.viewpoint === "elevation" },
    { key: "section:front", name: "cross section (viewpoint front)", de: "Querschnitt (Blickrichtung front)", met: (drawing) => drawing.kind === "section" && drawing.viewpoint === "front" },
    ...elevations,
  ];
}

/** 🗒️ The keys of the drawings a house lacks at a scale, in rule order: `site-plan`, `site-plan-name`, `site-plan-north-arrow`, `site-plan-levels`, `floor-plan:<storey>`, `section`, `section-cantilever` (1:500) or `roof-plan`, `section:elevation`, `section:front` (finer scales), `elevation:<viewpoint>:<facing>`. */
export function missingDrawings(asset: Asset, denominator: number): readonly string[] {
  const representation = asset.representations?.[String(denominator) as "50"];
  const drawings = representation?.status === "authored" ? (representation.drawings ?? []) : [];
  return requiredDrawings(asset, denominator, drawings).filter((item) => !drawings.some(item.met)).map((item) => item.key);
}

/** 🏠️ Every house and drawing finding of an asset. */
export function houseIssues(asset: Asset): readonly Issue[] {
  const out: Issue[] = [];
  const add = (path: string, code: string, en: string, de: string, data?: Issue["data"]): void => void out.push({ path, code, message: text(en, de), ...(data === undefined ? {} : { data }) });
  const building = asset.building;
  const house = asset.category === "houses";
  if (!house && building !== undefined) add("building", "building-forbidden", `Only the category "houses" has a building block; this asset is in "${asset.category}".`, `Nur die Kategorie "houses" hat einen Gebäudeblock; dieses Asset gehört zu "${asset.category}".`);
  if (house && building === undefined) add("building", "house-building-required", "A house needs its building block.", "Ein Haus braucht seinen Gebäudeblock.");
  if (house && !asset.tags.some((tag) => tag.id === "house")) add("tags", "house-tag-missing", 'A house carries the tag "house".', 'Ein Haus trägt das Schlagwort "house".');
  if (house && building !== undefined) {
    const storeys = building.storeys;
    const above = storeys.filter((storey) => !storey.belowGrade).length;
    if (above < 1 || above > 3) add("building.storeys", "house-storeys", `A house has 1 to 3 storeys above grade; this one has ${above}.`, `Ein Haus hat 1 bis 3 Geschosse über Terrain; dieses hat ${above}.`, { count: above });
    if (storeys.length - above > 1) add("building.storeys", "house-storeys", "A house has at most one storey below grade (the cellar).", "Ein Haus hat höchstens ein Geschoss unter Terrain (den Keller).");
    storeys.forEach((storey, index) => {
      const next = storeys[index + 1];
      if (next === undefined) return;
      if (!(next.floorLevelM > storey.floorLevelM)) add(`building.storeys[${index + 1}].floorLevelM`, "house-storeys", `Storey "${next.id}" must lie above "${storey.id}": storeys are ordered by floorLevelM.`, `Geschoss "${next.id}" muss über "${storey.id}" liegen: Geschosse sind nach floorLevelM geordnet.`);
      else if (storey.floorLevelM + storey.heightM > next.floorLevelM + 1e-9) add(`building.storeys[${index}].heightM`, "house-storeys", `Storey "${storey.id}" reaches ${(storey.floorLevelM + storey.heightM).toFixed(3)} m and overlaps "${next.id}" at ${next.floorLevelM} m.`, `Geschoss "${storey.id}" reicht bis ${(storey.floorLevelM + storey.heightM).toFixed(3)} m und überlappt "${next.id}" bei ${next.floorLevelM} m.`);
    });
    const known = new Set(storeys.map((storey) => storey.id));
    building.cantilevers.forEach((cantilever, index) => {
      if (!(cantilever.spanM > 0 && cantilever.spanM <= CANTILEVER_SPAN_MAX_M)) add(`building.cantilevers[${index}].spanM`, "house-cantilever-span", `Cantilever "${cantilever.id}" spans ${cantilever.spanM} m; a span lies in (0, ${CANTILEVER_SPAN_MAX_M}] m.`, `Auskragung "${cantilever.id}" spannt ${cantilever.spanM} m; eine Spannweite liegt in (0, ${CANTILEVER_SPAN_MAX_M}] m.`);
      if (!known.has(cantilever.storey)) add(`building.cantilevers[${index}].storey`, "house-storey-unknown", `Cantilever "${cantilever.id}" names the storey "${cantilever.storey}", which the building does not have.`, `Auskragung "${cantilever.id}" nennt das Geschoss "${cantilever.storey}", das das Gebäude nicht hat.`);
    });
    building.features.forEach((feature, index) => {
      if (!(BUILDING_FEATURES as readonly string[]).includes(feature)) add(`building.features[${index}]`, "house-feature-unknown", `The feature "${feature}" is unknown; features are ${BUILDING_FEATURES.join(", ")}.`, `Das Merkmal "${feature}" ist unbekannt; Merkmale sind ${BUILDING_FEATURES.join(", ")}.`);
    });
    const hasCourt = building.features.includes("rooftop-court");
    if (hasCourt && building.court === undefined) add("building.court", "house-court", 'The feature "rooftop-court" needs the court block.', 'Das Merkmal "rooftop-court" braucht den Platzblock.');
    if (!hasCourt && building.court !== undefined) add("building.court", "house-court", 'The court block exists without the feature "rooftop-court".', 'Der Platzblock besteht ohne das Merkmal "rooftop-court".');
    if (building.court !== undefined && !building.pipes.some((pipe) => pipe.role === "court-fence")) add("building.pipes", "house-court", 'The court fence is a pipe with the role "court-fence"; there is none.', 'Der Platzzaun ist ein Rohr mit der Rolle "court-fence"; es gibt keines.');
    for (const denominator of SCALE_DENOMINATORS) {
      const volume = asset.volumes?.[String(denominator) as "50"];
      if (volume === undefined || volume.status !== "authored") continue;
      const authored = volume as AuthoredVolume;
      const ids = new Set(authored.body.filter((solid) => solid.role === "ground").map((solid) => solid.id));
      building.site.terrainSolids.forEach((id, index) => {
        if (!ids.has(id)) add(`building.site.terrainSolids[${index}]`, "house-terrain-solid-unknown", `Terrain solid "${id}" is no ground solid of the body of the 1:${denominator} volume.`, `Geländekörper "${id}" ist kein Bodenkörper des Körpers im Volumen 1:${denominator}.`, { denominator });
      });
      authored.body.forEach((solid, index) => {
        if (!isRoof(solid)) return;
        const fall = roofFall(solid);
        if (fall > ROOF_FALL_MAX) add(`volumes.${denominator}.body[${index}]`, "house-roof-flat", `Roof solid "${solid.id}" (1:${denominator}) falls ${Number.isFinite(fall) ? (fall * 100).toFixed(1) + " %" : "everywhere (curved)"}; houses have flat roofs with falls of at most 2 %.`, `Dachkörper "${solid.id}" (1:${denominator}) fällt ${Number.isFinite(fall) ? (fall * 100).toFixed(1) + " %" : "überall (gekrümmt)"}; Häuser haben Flachdächer mit höchstens 2 % Gefälle.`, { denominator, fall });
      });
    }
  }
  for (const denominator of SCALE_DENOMINATORS) {
    const representation = asset.representations?.[String(denominator) as "50"];
    if (representation === undefined || representation.status !== "authored") continue;
    const path = `representations.${denominator}`;
    drawingIssues(asset, representation, path, add);
    if (!house || building === undefined) continue;
    const drawings = representation.drawings ?? [];
    for (const item of requiredDrawings(asset, denominator, drawings))
      if (!drawings.some(item.met)) add(`${path}.drawings`, "house-drawings", `The 1:${denominator} drawing set lacks the ${item.name}.`, `Der Zeichnungssatz 1:${denominator} enthält ${item.de} nicht.`, { denominator, missing: item.name, rule: item.key });
  }
  out.push(...layoutIssues(asset));
  return out;
}
