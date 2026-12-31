/** 🫒️ The old olive tree (Olea europaea) with an airy silver crown on a twisted stem, and its seasons: `node olive-tree.ts` rewrites crown, fruit and stem of `🗂️catalog/🌳️vegetation/olive-tree/🔣️.json`, its renditions and runs the season generator.
 *
 * What makes it an olive: a low, broad, broken crown of separate cushions through which one sees limbs and sky, bristling with narrow leaves, silver in the light and grey-green in the shade, on a short stem of thick cords wound about each other.
 *
 * @see ../r1/olive.ts — cushions, shoots and strands
 * @see ../m12/olive-tree.ts — the season generator
 */
import { restyle, type Drawing, type Dressed } from "../r1/restyle.ts";
import { solidsOf } from "../r1/mass.ts";
import { cushions, olives, OLIVE as ID, shoots, strands } from "../r1/olive.ts";
import { openAsset, rebase, turned, UP, world, type Piece, type Rebuild, type Vec } from "./base.ts";

const { frames } = openAsset(ID);
const FINE = [50, 100, 200] as const;
const fruitIds = new Set(FINE.flatMap((scale) => solidsOf(ID, scale, () => true).filter((solid) => solid.material === "olive-fruit").map((solid) => solid.id as string)));
const leafy = (id: string): boolean => /^(lo|up|tp|mi|sk|core|dim|fol)-/u.test(id) || fruitIds.has(id) || id.startsWith("fruit-") || id.startsWith("strand-") || id === "knot";
const marks = (id: string): boolean => /^(fol-|bark-ridge|bark-knot|stem-crack)/u.test(id);
const FRUIT = { 50: [0.09, 1, [0.03, 0.022, 0.022]], 100: [0.1, 1, [0.045, 0.034, 0.034]], 200: [0.12, 1, [0.08, 0.06, 0.06]] } as const;
const base = (scale: 50 | 100 | 200): Piece[] => [...cushions(), ...strands(scale === 200 ? 4 : 6, scale === 200 ? 0.17 : 0.135)];
const tree = (scale: 50 | 100 | 200, more: Partial<Rebuild>): Rebuild => {
  const [share, each, radii] = FRUIT[scale];
  return { drop: leafy, dropShapes: marks, pieces: [...base(scale), ...shoots(scale).map((shoot) => shoot.piece), ...olives(scale, "own", share, each, radii as unknown as Vec, "fruit", "olive-fruit")], ...more };
};

rebase(ID, Object.fromEntries(FINE.map((scale) => [scale, { drop: leafy, dropShapes: marks, pieces: base(scale) }])));
rebase(ID, {
  50: tree(50, { decisions: {
    silhouette: { en: "At 1:50 the olive is a low, broad, broken crown of twenty-one cushions with sky and limbs between them, bristling with narrow-leaved shoots, on a short stem of six thick cords of wood wound about each other.", de: "Bei 1:50 ist der Ölbaum eine niedrige, breite, durchbrochene Krone aus einundzwanzig Polstern mit Himmel und Ästen dazwischen, struppig von schmalblättrigen Trieben, auf einem kurzen Stamm aus sechs dicken, umeinander gewundenen Holzsträngen." },
    hatching: { en: "No hatching and no bark strokes: shoots of 60 to 95 cm with five pairs of narrow leaves stand out of the cushions, silver towards the light and grey-green in the shade; the strands of the stem are its bark.", de: "Keine Schraffur und keine Borkenstriche: Triebe von 60 bis 95 cm mit fünf Paaren schmaler Blätter stehen aus den Polstern, zum Licht hin silbern und im Schatten graugrün; die Stränge des Stamms sind seine Borke." },
  } }),
  100: tree(100, { decisions: { hatching: { en: "Fewer shoots of 70 to 120 cm with four pairs of leaves.", de: "Weniger Triebe von 70 bis 120 cm mit vier Blattpaaren." } } }),
  200: tree(200, { decisions: { hatching: { en: "Few shoots of 95 to 155 cm with three pairs of leaves.", de: "Wenige Triebe von 95 bis 155 cm mit drei Blattpaaren." } } }),
}, {
  edit: (open) => {
    const geometry = (open.representations as unknown as Record<string, { geometry: Record<string, { id: string; region?: string; regions?: string[] }[]> }>)["200"]!.geometry;
    for (const shapes of Object.values(geometry)) for (const shape of shapes) if (/^(lo|up)-\d-m$/u.test(shape.id)) { delete shape.region; shape.regions = ["leaf-shade", "spur-twig"]; }
  },
  notes: { en: "Twenty-one cushions of foliage stand apart on the ends of the scaffold limbs and carry narrow-leaved shoots and olives one by one; six strands wind about the stem from the root flare to the fork.", de: "Einundzwanzig Laubpolster stehen getrennt an den Enden der Leitäste und tragen schmalblättrige Triebe und Oliven einzeln; sechs Stränge winden sich vom Wurzelanlauf bis zur Gabel um den Stamm." } });

/** 🎭️ The renditions: stem, strands and limbs of the tree, its cushions and fewer, larger shoots. */
const limbs = (scale: number): Piece[] => solidsOf(ID, scale, (id) => /^(root-\d|trunk|ld|ld-b|sc-..[ab])$/u.test(id)).filter((solid) => solid.kind === "loft").map(({ weights: _weights, ...solid }) => ({ solid, at: world(frames[solid.bone]!, solid.sections[Math.floor(solid.sections.length / 2)]!.at), lift: -0.4 }));
function styled(coarse: 0 | 1, cushion: string, leaf: (light: number, i: number) => string, bark: string, limb: string): Drawing {
  const steps = [[300, 0.26, 0.95, 0.32, 4], [180, 0.34, 1.1, 0.42, 3], [100, 0.48, 1.35, 0.56, 3], [60, 0.65, 1.6, 0.8, 2], [48, 0.75, 1.7, 0.9, 2]] as const;
  return Object.fromEntries(([50, 100, 200, 500] as const).map((scale, k) => {
    const from = scale === 500 ? 200 : scale;
    return [`${scale}`, [...limbs(from).map((piece): Dressed => ({ ...piece, swatch: /^(root|trunk)/u.test(piece.solid.id) ? bark : limb })), { solid: turned(frames, "flare", "root-plate", "olive-bark", 0.35, [0, 0, 0], UP, [[0, 0.9], [0.08, 0.66], [0.3, 0.46], [0.7, 0.38]]), at: [0, 0.2, 0], lift: -0.3, swatch: bark }, ...strands(4, 0.17).map((piece): Dressed => ({ ...piece, swatch: bark, role: "detail" })), ...cushions().map((piece): Dressed => ({ ...piece, swatch: cushion })), ...shoots(from, steps[k + coarse]!).map(({ piece, light }, i): Dressed => ({ ...piece, penMm: undefined, swatch: leaf(light, i) }))]];
  }));
}
restyle(ID, {
  aquarell: styled(1, "sap-green-pale", (l, i) => (l < -0.1 ? "sap-green" : i % 3 === 0 ? "shadow-blue" : "sap-green-pale"), "sepia", "burnt-sienna"),
  futuristic: styled(0, "visor", (l) => (l < -0.1 ? "hull-lift" : "holo"), "hull-deep", "hull"),
  goofy: styled(1, "grass", () => "grass", "shade", "shade"),
  manga: styled(0, "tone-dark", (l, i) => (l < -0.1 ? "black" : i % 4 === 0 ? "tone-light" : "white"), "black", "black"),
  retro: styled(0, "teal-flat", (l, i) => (l < -0.1 ? "teal-flat" : i % 2 === 0 ? "cream" : "mustard-flat"), "brown-black", "burnt-orange-flat"),
}, { en: "A low, broken crown of separate cushions bristling with narrow silver leaves on a short stem of wound strands.", de: "Eine niedrige, durchbrochene Krone aus getrennten Polstern, struppig von schmalen silbernen Blättern, auf einem kurzen Stamm aus gewundenen Strängen." }, { en: "Built from the limbs, strands, cushions and shoots of the tree itself, so the seasons act on it alike.", de: "Aus den Ästen, Strängen, Polstern und Trieben des Baums selbst gebaut, sodass die Jahreszeiten gleich darauf wirken." });
await import("../m12/olive-tree.ts");
