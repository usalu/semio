/** 🔥️ The Italian cypress (Cupressus sempervirens 'Stricta') as one slim flame, and its seasons: `node italian-cypress.ts` rewrites the foliage of `🗂️catalog/🌳️vegetation/italian-cypress/🔣️.json`, its renditions and runs the season generator.
 *
 * What makes it this cypress: a column seven times as high as wide that is nothing but upright tongues of foliage pressed to one another, closed from the skirt to a single point; light on one side, dark on the other, without any seam across it.
 *
 * @see ../r1/cypress.ts — the tongues
 * @see ../m10/italian-cypress.ts — the season generator
 */
import { restyle, type Drawing, type Dressed } from "../r1/restyle.ts";
import { fitted, solidsOf, type Box } from "../r1/mass.ts";
import { CYPRESS as ID, CYPRESS_MASS, tongues } from "../r1/cypress.ts";
import { openAsset, rebase, turned, UP, type Piece, type Rebuild } from "./base.ts";

const { frames } = openAsset(ID);
const CORE: Box = [[-1.25, 1.325], [0.5, 17.4], [-1.28, 1.285]];
const FINE = [50, 100, 200] as const;
const region = (material: string): string => (material === "cypress-foliage-sun" ? "foliage-sun" : "foliage-shade");
const masses = (scale: 50 | 100 | 200): Piece[] => fitted(frames, solidsOf(ID, scale, CYPRESS_MASS), CORE, (solid) => ({ region: region(solid.material), lift: 0 }));
/** 🗼️ The single point of the column. */
const spire = (scale: number): Piece => ({ solid: turned(frames, "tongue-spire", "spire", "cypress-foliage-sun", 0.6, [0, 15.9, 0], UP, [[0, 0.24], [0.5, 0.3], [1.1, 0.21], [1.7, 0.1], [2.1, 0]]), at: [0, 17, -0.3], region: "foliage-sun", lift: 0.3, ...(scale > 0 ? { penMm: 0.13 } : {}) });
const old = (id: string): boolean => /^(spray|spire|foliage-sp|tongue)-?/u.test(id);
const gone = (id: string): boolean => id.startsWith("tongue-");
const column = (scale: 50 | 100 | 200, more: Partial<Rebuild>): Rebuild => ({ drop: gone, pieces: [...tongues(scale).map((tongue) => tongue.piece), spire(scale)], ...more });

rebase(ID, Object.fromEntries(FINE.map((scale) => [scale, { drop: gone, dropShapes: old, pieces: masses(scale) }])));
rebase(ID, {
  50: column(50, { decisions: {
    silhouette: { en: "At 1:50 the cypress is one slim flame 18 m high and 2.6 m wide, closed from the skirt to a single point; its outline is the row of tips of upright tongues of foliage.", de: "Bei 1:50 ist die Zypresse eine einzige schlanke Flamme, 18 m hoch und 2,6 m breit, vom Saum bis zu einer einzigen Spitze geschlossen; ihr Umriss ist die Reihe der Spitzen aufrechter Laubzungen." },
    hatching: { en: "No hatching: some 300 tongues of 1.1 to 1.9 m lie upright and close on the column, lighter on the side of the light, darker on the other, mixed where they meet.", de: "Keine Schraffur: rund 300 Zungen von 1,1 bis 1,9 m liegen aufrecht und dicht an der Säule, auf der Lichtseite heller, auf der anderen dunkler, gemischt, wo sie sich treffen." },
  } }),
  100: column(100, { decisions: { hatching: { en: "Fewer tongues of 1.5 to 2.4 m.", de: "Weniger Zungen von 1,5 bis 2,4 m." } } }),
  200: column(200, { decisions: { hatching: { en: "Fewer tongues of 2 to 3.3 m.", de: "Weniger Zungen von 2 bis 3,3 m." } } }),
}, {
  edit: (open) => {
    const [volume, drawing] = [open.volumes, open.representations].map((all) => (all as unknown as Record<string, { body: { material: string }[]; geometry: Record<string, { material?: string }[]> }>)["500"]!);
    for (const one of [...volume!.body, ...Object.values(drawing!.geometry).flat()]) if (one.material === "cypress-foliage-shade") one.material = "cypress-foliage-sun";
  },
  notes: { en: "Branch masses on the five trunk segments carry upright tongues of foliage one by one; sunlit and shaded foliage change over from tongue to tongue around the column, not at a height.", de: "Zweigmassen an den fünf Stammabschnitten tragen aufrechte Laubzungen, Zunge für Zunge; besonntes und beschattetes Laub wechseln rund um die Säule von Zunge zu Zunge, nicht auf einer Höhe." } });

/** 🎭️ The renditions: one turned flame under fewer, larger tongues. */
const flame = (): Piece => ({ solid: turned(frames, "foliage-spine", "trunk-1", "cypress-foliage-shade", 0.4, [0, 0, 0], UP, [[0.46, 0.4], [1.2, 0.85], [3, 1.08], [6, 1.2], [9, 1.18], [12, 0.98], [14.5, 0.68], [16.4, 0.36], [17.95, 0.01]]), at: [0, 8, 0] });
const stem = (): Piece => ({ solid: turned(frames, "stem", "trunk-1", "cypress-bark", 0.3, [0, 0, 0], UP, [[0, 0.36], [0.2, 0.26], [1.2, 0.2]]), at: [0, 0.4, 0], lift: -1 });
function styled(coarse: 0 | 1, body: string, tongue: (light: number, i: number) => string, bark: string): Drawing {
  const steps = [[170, 0.6, 2, 0.5], [100, 0.8, 2.6, 0.68], [60, 1.05, 3.3, 0.9], [26, 1.7, 4.4, 1.2], [16, 2.2, 5, 1.4]] as const;
  return Object.fromEntries(([50, 100, 200, 500] as const).map((scale, k) => [`${scale}`, [{ ...stem(), swatch: bark }, { ...flame(), swatch: body }, ...(scale === 500 ? tongues(200, steps[k + coarse]!) : tongues(scale, steps[k + coarse]!)).map(({ piece, light }, i): Dressed => ({ ...piece, penMm: undefined, swatch: tongue(light, i) }))]]));
}
restyle(ID, {
  aquarell: styled(1, "sap-green", (l, i) => (l < 0 ? "neutral-tint" : i % 3 === 0 ? "sap-green-pale" : "sap-green"), "sepia"),
  futuristic: styled(0, "hull-deep", (l) => (l < 0 ? "hull" : l < 0.3 ? "visor" : "holo"), "hull"),
  goofy: styled(1, "grass", () => "grass", "shade"),
  manga: styled(0, "black", (l, i) => (l < 0.02 ? "black" : i % 2 === 0 ? "tone-dark" : "white"), "black"),
  retro: styled(0, "teal-flat", (l, i) => (l > 0.2 && i % 3 === 0 ? "mustard-flat" : "teal-flat"), "brown-black"),
}, { en: "One slim flame of upright tongues, light on one side and dark on the other, closed to a single point.", de: "Eine schlanke Flamme aus aufrechten Zungen, auf einer Seite hell, auf der anderen dunkel, zu einer einzigen Spitze geschlossen." }, { en: "Built from the tongues of the tree itself, so the seasons act on it alike.", de: "Aus den Zungen des Baums selbst gebaut, sodass die Jahreszeiten gleich darauf wirken." });

await import("../m10/italian-cypress.ts");
