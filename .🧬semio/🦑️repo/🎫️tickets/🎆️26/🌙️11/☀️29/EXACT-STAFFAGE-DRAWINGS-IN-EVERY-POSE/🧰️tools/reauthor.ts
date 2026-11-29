/** 🌿️ Re-authors the parts of an asset that were drawn as stacks of plates (or as flat outlines fitted to one pose) as `body` shapes: reauthor.ts <agave | hosta-clump | date-palm | bamboo-clump> --out <file>.
 * Per authored scale: the replaced shapes of a bone, material and thermal region (in each view) become ONE shape of kind `body` with the same id in the side elevation, the front elevation and the plan, naming every body solid of that bone, material and region that is neither a `texture` nor a `slender` solid (a solid of another material on a bone with a single such shape belongs to that shape: the boot under a crown drawn as one outline). It keeps role, tone, region, material, pen and hatch of the shapes it replaces (the bamboo binds the sunlit tone 0.66 to `leaves-sun` and the shaded 0.5 to `leaves-shade` in every view, as its plan and its solids do; some outlines of its elevations named the other region), takes the place of the first of them in the list and the paint order `z` of the nearest of them; in a view that drew none of them (a part hidden there) it lies under every other shape. Only the lines of the replaced shapes and the decision texts change in the text of the file; every other byte is kept. The culms, branches and branchlets of the bamboo, drawn until now as flat strokes that are right in the rig plane only, become filled body shapes of their slender solids (the culm of a bone with the 0.2 mm pen, the smallest printable feature, so that a culm of 0.03 mm on paper prints; its branches with the 0.13 mm pen; one per bone for the culm, bound to the region `culms` in every view, and one for its branches). Prints one `BODY` line per scale and refuses when a replaced shape finds no solid or a solid of such a bone is left without a drawing. Idempotent. */
import { parseArgs } from "node:util";
import { writeFileSync } from "node:fs";
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";

type Shape = { id: string; bone: string; role: string; z: number; filled: boolean; tone: number; region?: string; regions?: string[]; material?: string; hatch?: string; penMm?: number; kind: string; solid?: { kind: string }; of?: string[] };
type Solid = { id: string; bone: string; material: string; role: string; texture?: boolean; slender?: boolean };
type Text = { readonly key: string; readonly language: "en" | "de"; readonly find: RegExp | string; readonly put: string };
type Family = { readonly replaced: (shape: Shape) => boolean; readonly id: (shape: Shape) => string; readonly region?: (shape: Shape) => string; readonly split?: (shape: Shape) => string; readonly drawn?: (solid: Solid) => boolean; readonly alike?: (solid: Solid, sample: Shape) => boolean; readonly as?: (sample: Shape) => Partial<Shape> };
type Rule = { readonly families: readonly Family[]; readonly texts: readonly Text[] };

const PIECE = { en: "Each of these outlines is a body shape: the projection of the solids of its bone themselves, so it is the body in every pose and at every clip instant. A part is painted as one piece, so where it passes both in front of and behind another part the nearer end decides.", de: "Jeder dieser Umrisse ist eine Körperform: die Projektion der Körper seines Knochens selbst, sodass er in jeder Pose und zu jedem Clip-Zeitpunkt der Körper ist. Ein Teil wird als ein Stück gemalt; wo es sowohl vor als auch hinter einem anderen Teil liegt, entscheidet das nähere Ende." } as const;
const plates = (pieces: Record<"en" | "de", RegExp>): readonly Text[] => (["en", "de"] as const).map((language) => ({ key: "silhouette", language, find: pieces[language], put: PIECE[language] }));
const outline = (shape: Shape): boolean => shape.filled && /-outline(-\d+)?$/u.test(shape.id) && shape.solid?.kind === "extruded";
const base = (shape: Shape): string => shape.id.replace(/-outline(-\d+)?$/u, "-outline");
const RULES: Record<string, Rule> = {
  agave: { families: [{ replaced: outline, id: base }], texts: plates({ en: /A part that reaches deeper than 0\.3 m along the viewing direction is drawn as several plates, one per 0\.3 m of depth, so that it keeps its depth in every pose\./u, de: /Ein Teil, das in Blickrichtung tiefer als 0,3 m reicht, ist als mehrere Platten gezeichnet, eine je 0,3 m Tiefe, sodass es in jeder Pose seine Tiefe behält\./u }) },
  "date-palm": { families: [{ replaced: outline, id: base }], texts: plates({ en: /A part that reaches deeper than 0\.5 m along the viewing direction is drawn as several plates, one per 0\.5 m of depth, so that it keeps its depth in every pose\./u, de: /Ein Teil, das in Blickrichtung tiefer als 0,5 m reicht, ist als mehrere Platten gezeichnet, eine je 0,5 m Tiefe, sodass es in jeder Pose seine Tiefe behält\./u }) },
  "hosta-clump": {
    families: [{ replaced: outline, id: base }],
    texts: [
      { key: "silhouette", language: "en", find: /A part that reaches deeper than 40 mm along the viewing direction is drawn as several plates, one per 40 mm of depth, so that it keeps its depth in every pose; the midrib and the third vein of each half are strokes\./u, put: `${PIECE.en} The midrib and the third vein of each half are strokes.` },
      { key: "silhouette", language: "de", find: /Ein Teil, das in Blickrichtung tiefer als 40 mm reicht, ist als mehrere Platten gezeichnet, eine je 40 mm Tiefe, sodass es in jeder Pose seine Tiefe behält; die Mittelrippe und die dritte Ader jeder Hälfte sind Striche\./u, put: `${PIECE.de} Die Mittelrippe und die dritte Ader jeder Hälfte sind Striche.` },
      { key: "silhouette", language: "en", find: /; a part deeper than 40 mm along the viewing direction is several plates, one per 40 mm of depth; the midrib is a stroke\./u, put: `; the midrib is a stroke. ${PIECE.en}` },
      { key: "silhouette", language: "de", find: /; ein Teil, das in Blickrichtung tiefer als 40 mm reicht, besteht aus mehreren Platten, eine je 40 mm Tiefe; die Mittelrippe ist ein Strich\./u, put: `; die Mittelrippe ist ein Strich. ${PIECE.de}` },
      { key: "silhouette", language: "en", find: /; a part deeper than 30 mm along the viewing direction is several plates, one per 30 mm of depth\./u, put: `. ${PIECE.en}` },
      { key: "silhouette", language: "de", find: /; ein Teil, das in Blickrichtung tiefer als 30 mm reicht, besteht aus mehreren Platten, eine je 30 mm Tiefe\./u, put: `. ${PIECE.de}` },
    ],
  },
  "bamboo-clump": {
    families: [
      {
        replaced: (shape) => shape.filled && shape.material === "bamboo-leaf" && shape.kind !== "body",
        id: (shape) => `${shape.bone}-tone-${Math.round(shape.tone * 100)}-outline`,
        region: (shape) => {
          if (shape.tone !== 0.66 && shape.tone !== 0.5) throw new Error(`${shape.id}: a foliage tone that is neither the sunlit 0.66 nor the shaded 0.5`);
          return shape.tone === 0.66 ? "leaves-sun" : "leaves-shade";
        },
        drawn: (solid) => solid.material === "bamboo-leaf",
      },
      {
        replaced: (shape) => !shape.filled && shape.material === "bamboo-culm" && /-stroke-\d+(-mvs)?$/u.test(shape.id),
        id: (shape) => `${shape.bone}-${shape.role === "body" ? "culm" : "branches"}`,
        region: (shape) => (shape.role === "body" ? "culms" : (undefined as unknown as string)),
        split: (shape) => shape.role,
        drawn: (solid) => solid.slender === true && solid.material === "bamboo-culm",
        alike: (solid, sample) => solid.role === sample.role,
        as: (sample) => ({ filled: true, penMm: sample.role === "body" ? 0.2 : 0.13 }),
      },
    ],
    texts: [
      { key: "merged", language: "en", find: / Leaves that meet edge to edge are drawn grown together: a gap narrower than 0\.01 mm on paper between the outlines of one bone and light is closed along its length\./u, put: " The outline of one bone and light is a body shape: the union of what its leaf solids themselves cast, so it is the foliage in every pose and at every clip instant; leaves that meet edge to edge are one outline where their solids touch." },
      { key: "merged", language: "de", find: / Blätter, die Kante an Kante liegen, sind zusammengewachsen gezeichnet: ein Spalt unter 0,01 mm auf dem Papier zwischen den Umrissen eines Knochens und einer Belichtung ist auf seiner Länge geschlossen\./u, put: " Der Umriss eines Knochens und einer Belichtung ist eine Körperform: die Vereinigung dessen, was seine Blattkörper selbst werfen, sodass er in jeder Pose und zu jedem Clip-Zeitpunkt das Laub ist; Blätter, die Kante an Kante liegen, bilden einen Umriss, wo ihre Körper sich berühren." },
      { key: "silhouette", language: "en", find: "the branches and the branchlets as strokes along their centre lines at their true width, the node rings as strokes", put: "the branches and the branchlets by the outline of their solids, the node rings as strokes" },
      { key: "silhouette", language: "de", find: "die Äste und die Zweige als Striche entlang ihrer Mittellinien in wahrer Breite, die Knotenringe als Striche", put: "die Äste und die Zweige als Umriss ihrer Körper, die Knotenringe als Striche" },
      { key: "silhouette", language: "en", find: "culms and both branches of every node as strokes along their centre lines, node rings as strokes", put: "culms and both branches of every node by the outline of their solids, node rings as strokes" },
      { key: "silhouette", language: "de", find: "Halme und beide Äste jedes Knotens als Striche entlang ihrer Mittellinien, Knotenringe als Striche", put: "Halme und beide Äste jedes Knotens als Umriss ihrer Körper, Knotenringe als Striche" },
      { key: "silhouette", language: "en", find: "six culms as strokes along their centre lines and", put: "six culms by the outline of their solids and" },
      { key: "silhouette", language: "de", find: "sechs Halme als Striche entlang ihrer Mittellinien und", put: "sechs Halme als Umriss ihrer Körper und" },
      { key: "silhouette", language: "en", find: "six culms as strokes and", put: "six culms by the outline of their solids and" },
      { key: "silhouette", language: "de", find: "sechs Halme als Striche und", put: "sechs Halme als Umriss ihrer Körper und" },
      { key: "thinElements", language: "en", find: "culms, branches and branchlets are strokes at their true width, at least 0.13 mm, at their true position.", put: "culms, branches and branchlets are body shapes: the filled outline of their solids at their true width and position in every pose, the culms drawn with the 0.2 mm pen (the smallest printable feature), branches and branchlets with the 0.13 mm pen." },
      { key: "thinElements", language: "de", find: "Halme, Äste und Zweige sind Striche in wahrer Breite, mindestens 0,13 mm, an ihrer wahren Lage.", put: "Halme, Äste und Zweige sind Körperformen: der gefüllte Umriss ihrer Körper in wahrer Breite und Lage in jeder Pose, die Halme mit dem 0,2-mm-Stift (dem kleinsten druckbaren Merkmal) gezeichnet, Äste und Zweige mit dem 0,13-mm-Stift." },
      { key: "thinElements", language: "en", find: "culms and branches are strokes at their true width, at least 0.13 mm, at their true position.", put: "culms and branches are body shapes: the filled outline of their solids at their true width and position in every pose, the culms drawn with the 0.2 mm pen (the smallest printable feature), the branches with the 0.13 mm pen." },
      { key: "thinElements", language: "de", find: "Halme und Äste sind Striche in wahrer Breite, mindestens 0,13 mm, an ihrer wahren Lage.", put: "Halme und Äste sind Körperformen: der gefüllte Umriss ihrer Körper in wahrer Breite und Lage in jeder Pose, die Halme mit dem 0,2-mm-Stift (dem kleinsten druckbaren Merkmal) gezeichnet, die Äste mit dem 0,13-mm-Stift." },
      { key: "thinElements", language: "en", find: "are strokes of the 0.13 mm pen or their true width on their true axes.", put: "are body shapes: the filled outline of their solids on their true axes in every pose, drawn with the 0.2 mm pen, the smallest printable feature." },
      { key: "thinElements", language: "de", find: "sind Striche des 0,13-mm-Stifts oder ihrer wahren Breite auf ihren wahren Achsen.", put: "sind Körperformen: der gefüllte Umriss ihrer Körper auf ihren wahren Achsen in jeder Pose, mit dem 0,2-mm-Stift gezeichnet, dem kleinsten druckbaren Merkmal." },
      { key: "thinElements", language: "en", find: "The culms are single body strokes on their true axes: at 2 mm per metre their 16 to 29 mm are below the pen.", put: "The culms are body shapes on their true axes in every pose: at 2 mm per metre their 16 to 29 mm are below the 0.2 mm pen that draws their outline, the smallest printable feature." },
      { key: "thinElements", language: "de", find: "Die Halme sind einzelne Körperstriche auf ihren wahren Achsen: bei 2 mm je Meter liegen ihre 16 bis 29 mm unter dem Stift.", put: "Die Halme sind Körperformen auf ihren wahren Achsen in jeder Pose: bei 2 mm je Meter liegen ihre 16 bis 29 mm unter dem 0,2-mm-Stift, der ihren Umriss zeichnet, dem kleinsten druckbaren Merkmal." },
    ],
  },
};

const { values, positionals } = parseArgs({ allowPositionals: true, options: { out: { type: "string" } } });
const read = readDoc(positionals[0]!);
const asset = read.doc.asset;
const rule = RULES[asset.id as string];
if (rule === undefined || values.out === undefined) throw new Error("reauthor.ts <agave | hosta-clump | date-palm | bamboo-clump> --out <file>");
let text = read.text;
const VIEWS = ["elevation", "front", "plan"] as const;
const line = (shape: Shape): string => JSON.stringify(shape).replace(/([,:])(?=(?:[^"\\]|\\.|"(?:[^"\\]|\\.)*")*$)/gu, "$1 ");

/** 🧭️ The span of the value at a path of keys in JSON text. */
function spanOf(source: string, path: readonly string[]): [number, number] {
  let at = 0;
  const space = (): void => { while (/\s/u.test(source[at]!)) at++; };
  const skip = (): void => {
    space();
    const c = source[at]!;
    if (c === '"') { at++; while (source[at] !== '"') at += source[at] === "\\" ? 2 : 1; at++; return; }
    if (c === "{" || c === "[") {
      at++;
      for (;;) { space(); if (source[at] === "}" || source[at] === "]") { at++; return; } if (source[at] === ",") { at++; continue; } if (c === "{") { skip(); space(); at++; } skip(); }
    }
    while (/[^,\]}\s]/u.test(source[at]!)) at++;
  };
  for (const key of path) {
    space();
    if (source[at] !== "{") throw new Error(`no object at ${path.join(".")}`);
    at++;
    for (;;) {
      space();
      if (source[at] === ",") { at++; continue; }
      if (source[at] === "}") throw new Error(`no ${key} in ${path.join(".")}`);
      const start = at;
      skip();
      const name = JSON.parse(source.slice(start, at)) as string;
      space();
      at++;
      if (name === key) break;
      skip();
    }
  }
  space();
  const start = at;
  skip();
  return [start, at];
}

for (const scale of ["50", "100", "200", "500"]) {
  const rep = asset.representations[scale];
  const volume = asset.volumes[scale];
  if (rep?.status !== "authored" || volume?.status !== "authored") continue;
  const summary: string[] = [];
  const regionOf = new Map<string, string>((volume.thermal as { of?: string; region: string }[]).filter((entry) => entry.of !== undefined).map((entry) => [entry.of!, entry.region]));
  for (const [index, family] of rule.families.entries()) {
  const lit = (shape: Shape): Shape => (family.region === undefined ? shape : { ...shape, region: family.region(shape) });
  const keyOf = (shape: Shape): string => `${shape.bone}|${shape.material}|${lit(shape).region ?? (shape.regions ?? []).join("+")}|${family.split?.(shape) ?? ""}`;
  const groups = new Map<string, { sample: Shape; id: string; of: string[] }>();
  for (const view of VIEWS) for (const shape of rep.geometry[view] as Shape[]) if (family.replaced(shape) && !groups.has(keyOf(shape))) groups.set(keyOf(shape), { sample: lit(shape), id: family.id(shape), of: [] });
  if (groups.size === 0) continue;
  const bones = new Set([...groups.values()].map((group) => group.sample.bone));
  const stray: string[] = [];
  for (const solid of volume.body as Solid[]) {
    if (!bones.has(solid.bone) || !(family.drawn ?? ((candidate: Solid) => candidate.texture !== true && candidate.slender !== true))(solid)) continue;
    const region = regionOf.get(solid.id);
    const mine = [...groups.values()].filter(({ sample }) => sample.bone === solid.bone);
    const alike = mine.filter(({ sample }) => sample.material === solid.material && (region === undefined || sample.region === undefined || sample.region === region || (sample.regions ?? []).includes(region)) && (family.alike?.(solid, sample) ?? true));
    const fits = alike.length === 0 && mine.length === 1 ? mine : alike;
    if (fits.length === 1) fits[0]!.of.push(solid.id);
    else stray.push(`${solid.id}@${solid.bone} (${solid.material}, ${region ?? "no region"}): ${fits.length} shapes`);
  }
  const empty = [...groups.values()].filter((group) => group.of.length === 0).map((group) => group.id);
  const ids = [...groups.values()].map((group) => group.id);
  if (new Set(ids).size !== ids.length) throw new Error(`1:${scale}: two parts would share an id: ${ids.filter((id, i) => ids.indexOf(id) !== i).join(", ")}`);
  if (empty.length > 0 || stray.length > 0) throw new Error(`1:${scale}: shapes without solid: ${empty.join(", ") || "none"}; solids without shape: ${stray.slice(0, 12).join("; ") || "none"}${stray.length > 12 ? ` and ${stray.length - 12} more` : ""}`);
  const counts: string[] = [];
  for (const view of VIEWS) {
    const shapes = rep.geometry[view] as Shape[];
    const [start, end] = spanOf(text, ["asset", "representations", scale, "geometry", view]);
    const inner = text.slice(start + 1, end - 1);
    const lines = inner.split("\n").filter((entry) => entry.trim() !== "");
    const indent = /^\s*/u.exec(lines[0] ?? "")![0];
    if (lines.length !== shapes.length || lines.some((entry, i) => (JSON.parse(entry.trim().replace(/,$/u, "")) as Shape).id !== shapes[i]!.id)) throw new Error(`1:${scale} ${view}: the shapes are not one per line`);
    const floor = Math.min(...shapes.map((shape) => shape.z));
    const out: { shape: Shape; text: string }[] = [];
    const placed = new Set<string>();
    shapes.forEach((shape, i) => {
      if (!family.replaced(shape)) return void out.push({ shape, text: lines[i]!.trim().replace(/,$/u, "") });
      const key = keyOf(shape);
      if (placed.has(key)) return;
      placed.add(key);
      const group = groups.get(key)!;
      const mine = shapes.filter((other) => family.replaced(other) && keyOf(other) === key);
      const nearest = lit(mine.reduce((best, other) => (other.z > best.z ? other : best)));
      const { id: _id, z: _z, kind: _kind, solid: _solid, ...kept } = Object.fromEntries(Object.entries(nearest).filter(([name]) => ["id", "bone", "role", "z", "filled", "tone", "region", "regions", "material", "hatch", "penMm", "kind", "solid"].includes(name))) as Shape;
      const body = { id: group.id, ...kept, ...family.as?.(nearest), z: nearest.z, kind: "body", of: group.of } as unknown as Shape;
      const { z, ...rest } = body;
      const ordered = { id: rest.id, bone: rest.bone, role: rest.role, z, ...Object.fromEntries(Object.entries(rest).filter(([name]) => !["id", "bone", "role"].includes(name))) } as Shape;
      out.push({ shape: ordered, text: line(ordered) });
    });
    let under = 0;
    for (const [key, group] of groups) {
      if (placed.has(key)) continue;
      const { sample } = group;
      const hidden = { id: group.id, bone: sample.bone, role: sample.role, z: Math.round((floor - 0.001 * ++under) * 1e4) / 1e4, filled: true, tone: sample.tone, ...(sample.region === undefined ? {} : { region: sample.region }), ...(sample.regions === undefined ? {} : { regions: sample.regions }), ...(sample.material === undefined ? {} : { material: sample.material }), ...(sample.penMm === undefined ? {} : { penMm: sample.penMm }), ...family.as?.(sample), kind: "body", of: group.of } as Shape;
      out.unshift({ shape: hidden, text: line(hidden) });
    }
    counts.push(`${view} ${shapes.length} -> ${out.length} shapes (${shapes.filter(family.replaced).length} replaced by ${placed.size}, ${under} under the others)`);
    rep.geometry[view] = out.map((entry) => entry.shape);
    const tail = /\n\s*$/u.exec(inner)?.[0] ?? "\n";
    text = `${text.slice(0, start + 1)}\n${out.map((entry) => indent + entry.text).join(",\n")}${tail}${text.slice(end - 1)}`;
  }
  summary.push(`family ${index + 1}: ${groups.size} body shapes of ${[...groups.values()].reduce((n, group) => n + group.of.length, 0)} solids; ${counts.join("; ")}`);
  }
  if (summary.length === 0) continue;
  for (const { key, language, find, put } of rule.texts) {
    const was = rep.decisions[key][language] as string;
    if (typeof find === "string" ? !was.includes(find) : !find.test(was)) continue;
    const now = was.replace(find, put);
    const [start, end] = spanOf(text, ["asset", "representations", scale, "decisions", key, language]);
    if (JSON.parse(text.slice(start, end)) !== was) throw new Error(`1:${scale}: the decision ${key} (${language}) is not where it is expected`);
    text = text.slice(0, start) + JSON.stringify(now) + text.slice(end);
    rep.decisions[key][language] = now;
  }
  console.log(`BODY ${asset.id} 1:${scale}: ${summary.join(" | ")}`);
}
if (JSON.stringify(JSON.parse(text)) !== JSON.stringify(read.doc)) throw new Error("the rewritten text is not the rewritten document");
if (text === read.text) console.log(`${asset.id}: unchanged`);
writeFileSync(values.out, text);
console.log(`written ${values.out} (${text.length} characters, was ${read.text.length})`);
