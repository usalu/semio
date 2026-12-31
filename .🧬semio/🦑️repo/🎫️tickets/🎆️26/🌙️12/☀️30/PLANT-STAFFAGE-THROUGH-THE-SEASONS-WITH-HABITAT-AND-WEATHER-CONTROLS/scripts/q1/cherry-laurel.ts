/** 🌿️ The cherry laurel (Prunus laurocerasus) by its big glossy leaves, and its seasons: `node cherry-laurel.ts` rewrites the foliage of `🗂️catalog/🌳️vegetation/cherry-laurel/🔣️.json`, its renditions and runs the season generator.
 *
 * What makes it cherry laurel: a broad evergreen shrub on several stems whose leaves are so big that every one is seen, long pointed ovals in loose whorls, those that face the sky shining light, the others dark. The five leaf masses stay on their bones as the dark inside, drawn in by the depth of a whorl.
 *
 * @see ../r1/laurel.ts — the leaves
 * @see ../m11/cherry-laurel.ts — the season generator
 */
import { restyle, type Drawing, type Dressed } from "../r1/restyle.ts";
import { eggs, fitted, solidsOf, type Box } from "../r1/mass.ts";
import { LAUREL as ID, LAUREL_MASS, laurelLeaves } from "../r1/laurel.ts";
import { openAsset, rebase, turned, UP, world, type Piece, type Rebuild, type Vec } from "./base.ts";

const { frames, asset } = openAsset(ID);
const CORE: Box = [[-1.73, 1.72], [0.5, 2.92], [-1.6, 1.39]];
const FINE = [50, 100, 200] as const;
const masses = (scale: 50 | 100 | 200): Piece[] => fitted(frames, solidsOf(ID, scale, LAUREL_MASS), CORE, () => ({ region: "leaf-sun", lift: 0 }));
const old = (id: string): boolean => /^(crown-\d$|leaf-)/u.test(id);
const gone = (id: string): boolean => /^leaf-(lit|dim)-/u.test(id);
const shrub = (scale: 50 | 100 | 200, more: Partial<Rebuild>): Rebuild => ({ drop: gone, pieces: laurelLeaves(scale), ...more });

rebase(ID, Object.fromEntries(FINE.map((scale) => [scale, { drop: gone, dropShapes: old, pieces: masses(scale) }])));
rebase(ID, {
  50: shrub(50, { decisions: { hatching: { en: "No hatching and no leaf strokes: the leaves themselves are drawn, pointed ovals of 16 to 24 cm in loose whorls of five over the dark inside of the shrub, light where they face the sky.", de: "Keine Schraffur und keine Blattstriche: die Blätter selbst sind gezeichnet, spitze Ovale von 16 bis 24 cm in lockeren Quirlen zu fünft über dem dunklen Inneren des Strauchs, hell, wo sie zum Himmel weisen." } } }),
  100: shrub(100, { decisions: { hatching: { en: "Whorls of four leaves drawn 24 to 35 cm.", de: "Quirle aus vier Blättern, 24 bis 35 cm gezeichnet." } } }),
  200: shrub(200, { decisions: { hatching: { en: "A few whorls of four leaves drawn 37 to 53 cm.", de: "Wenige Quirle aus vier Blättern, 37 bis 53 cm gezeichnet." } } }),
}, { notes: { en: "Five leaf masses on five stems carry the big leaves one by one in loose whorls; the leaves that face the light are named apart so that the seasons can let them shine.", de: "Fünf Laubmassen auf fünf Stämmen tragen die grossen Blätter einzeln in lockeren Quirlen; die Blätter, die zum Licht weisen, sind eigens benannt, damit die Jahreszeiten sie glänzen lassen können." } });

/** 🎭️ The renditions: the stems, the masses as eggs and fewer, larger leaves. */
const stems = (scale: number): Piece[] => (asset.volumes as unknown as Record<string, { body: { id: string; kind: string; bone: string; sections?: { at: Vec }[] }[] }>)[`${scale}`]!.body.filter((solid) => /^stem-/u.test(solid.id) && solid.kind === "loft").map((solid) => ({ solid: { ...solid, role: "body" } as never, at: world(frames[solid.bone]!, solid.sections![Math.floor(solid.sections!.length / 2)]!.at), lift: -0.6 }));
const bed = (): Piece => ({ solid: turned(frames, "mulch", "root-plate", "bark-mulch", 0.3, [0, 0, 0], UP, [[0, 0.74], [0.02, 0.7], [0.03, 0.1]]), at: [0, 0, 0], lift: -1 });
function styled(coarse: 0 | 1, mass: string, leaf: (lit: boolean, i: number) => string, bark: string, mulch: string): Drawing {
  const steps = [[100, 0.36, 0.3, 0.125, 4], [60, 0.48, 0.42, 0.18, 4], [34, 0.66, 0.58, 0.26, 3], [16, 1, 0.8, 0.4, 3], [12, 1.2, 0.9, 0.46, 3]] as const;
  return Object.fromEntries(([50, 100, 200, 500] as const).map((scale, k) => {
    const from = scale === 500 ? 200 : scale;
    return [`${scale}`, [{ ...bed(), swatch: mulch }, ...stems(from).map((piece): Dressed => ({ ...piece, swatch: bark })), ...eggs(frames, solidsOf(ID, from, LAUREL_MASS)).map((piece): Dressed => ({ ...piece, swatch: mass })), ...laurelLeaves(from, steps[k + coarse]!).map((piece, i): Dressed => ({ ...piece, penMm: undefined, swatch: leaf(piece.solid.id.includes("lit"), i) }))]];
  }));
}
restyle(ID, {
  aquarell: styled(1, "sap-green", (lit, i) => (lit ? "sap-green-pale" : i % 3 === 0 ? "neutral-tint" : "sap-green"), "sepia", "burnt-sienna"),
  futuristic: styled(0, "hull-deep", (lit) => (lit ? "cyan" : "visor"), "hull", "hull"),
  goofy: styled(1, "grass", () => "grass", "shade", "shade"),
  manga: styled(0, "black", (lit, i) => (lit ? "white" : i % 3 === 0 ? "tone-dark" : "black"), "black", "black"),
  retro: styled(0, "teal-flat", (lit, i) => (lit && i % 2 === 0 ? "mustard-flat" : "teal-flat"), "brown-black", "brown-black"),
}, { en: "A broad shrub on several stems whose big pointed leaves stand in whorls, light towards the sky and dark below.", de: "Ein breiter Strauch auf mehreren Stämmen, dessen grosse spitze Blätter in Quirlen stehen, zum Himmel hin hell und unten dunkel." }, { en: "Built from the stems, masses and leaves of the shrub itself, so the seasons act on it alike.", de: "Aus den Stämmen, Massen und Blättern des Strauchs selbst gebaut, sodass die Jahreszeiten gleich darauf wirken." });
await import("../m11/cherry-laurel.ts");
