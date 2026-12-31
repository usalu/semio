/** 🏹️ The English yew (Taxus baccata) as a feathery dark mass, and its seasons: `node english-yew.ts` rewrites the crown of `🗂️catalog/🌳️vegetation/english-yew/🔣️.json`, its renditions and runs the season generator.
 *
 * What makes it yew: a broad, dense, dark dome on a short red-brown fluted bole, whose whole skin is flat, nodding, comb-like shoots; no part of the outline is smooth and no light and dark half meet at a line. The twelve needle masses stay on their bones, drawn in a little; one dark body, over which hang single sprays, lighter towards the sky, dark in the flanks and below.
 *
 * @see ../r1/yew.ts — the sprays
 * @see ../m10/english-yew.ts — the season generator
 */
import { lit, restyle, type Drawing, type Dressed } from "../r1/restyle.ts";
import { eggs, fitted, solidsOf, type Box } from "../r1/mass.ts";
import { yewSprays, YEW as ID, YEW_BOX, YEW_MASS } from "../r1/yew.ts";
import { openAsset, rebase, rod, turned, UP, type Piece, type Rebuild, type Vec } from "./base.ts";

const { frames } = openAsset(ID);
const CORE: Box = [[-4.92, 5.3], [2.12, 11.95], [-4.87, 5.36]];
const SCALES = [50, 100, 200, 500] as const;
const masses = (scale: 50 | 100 | 200 | 500): Piece[] => fitted(frames, solidsOf(ID, scale, YEW_MASS).map((solid) => ({ ...solid, material: scale === 500 ? "yew-needles-sun" : "yew-needles-shade" })), scale === 500 ? YEW_BOX : CORE, (solid) => ({ region: scale === 500 && /upper|top/u.test(solid.id) ? "needles-sun" : "needles-shade", lift: 0 }));
const old = (id: string): boolean => /^mass-|^spray-/u.test(id);
const gone = (id: string): boolean => id.startsWith("spray-");
const crown = (sprays: readonly Piece[], more: Partial<Rebuild>): Rebuild => ({ drop: gone, pieces: sprays, ...more });

rebase(ID, Object.fromEntries(SCALES.map((scale) => [scale, { drop: gone, dropShapes: old, pieces: masses(scale) }])));
rebase(ID, {
  50: crown(yewSprays(50).map((spray) => spray.piece), {
    decisions: {
      silhouette: { en: "At 1:50 the yew is drawn in full: a broad dark dome on a short, fluted, red-brown bole; its outline is the feathery ends of flat, nodding shoots, nowhere a smooth arc.", de: "Bei 1:50 ist die Eibe vollständig gezeichnet: eine breite dunkle Kuppel auf kurzem, gefurchtem, rotbraunem Stamm; ihr Umriss sind die fiedrigen Enden flacher, nickender Triebe, nirgends ein glatter Bogen." },
      hatching: { en: "No hatching: flat sprays of 0.8 to 1.2 m, each with seven pairs of side shoots, lie over the needle masses like feathers, lighter towards the sky and darker in the flanks and below.", de: "Keine Schraffur: flache Zweige von 0,8 bis 1,2 m mit je sieben Paaren von Seitentrieben liegen wie Federn über den Nadelmassen, zum Himmel hin heller, an den Flanken und unten dunkler." },
    },
  }),
  100: crown(yewSprays(100).map((spray) => spray.piece), { decisions: { hatching: { en: "Sprays of 1.1 to 1.6 m with five pairs of side shoots.", de: "Zweige von 1,1 bis 1,6 m mit fünf Paaren von Seitentrieben." } } }),
  200: crown(yewSprays(200).map((spray) => spray.piece), { decisions: { hatching: { en: "Sprays of 1.5 to 2.3 m with four pairs of side shoots.", de: "Zweige von 1,5 bis 2,3 m mit vier Paaren von Seitentrieben." } } }),
}, { notes: { en: "Twelve needle masses on the limbs and the leader carry flat feathery sprays one by one; sunlit and shaded needles change over from spray to spray, not from mass to mass.", de: "Zwölf Nadelmassen an den Ästen und am Leittrieb tragen flache, fiedrige Zweige, Zweig für Zweig; besonnte und beschattete Nadeln wechseln von Zweig zu Zweig, nicht von Masse zu Masse." } });

/** 🎭️ The renditions: the dome as round masses under fewer, larger sprays, on the bole and the first limbs. */
const HEART: Vec = [0.2, 6, 0.2];
const wood = (): Piece[] => [
  { solid: turned(frames, "bole", "trunk", "yew-bark", 0.35, [0, 0, 0], UP, [[0, 1], [0.12, 0.8], [0.4, 0.56], [1.2, 0.48], [2.6, 0.5], [3.4, 0.4]]), at: [0, 1.2, 0], lift: -1 },
  { solid: rod(frames, "fork-1", "trunk", "yew-bark", 0.35, [[0, 1.8, 0], [-1.6, 3.2, -0.5]], [0.3, 0.2]), at: [-0.5, 2.4, 0], lift: -1 },
  { solid: rod(frames, "fork-2", "trunk", "yew-bark", 0.35, [[0, 1.9, 0], [1.6, 3.3, 0.4]], [0.3, 0.2]), at: [0.5, 2.4, 0], lift: -1 },
];
function styled(coarse: 0 | 1, mass: string, spray: (light: number, i: number) => string, bark: string): Drawing {
  const steps = [[210, 0.95, 1.5, 0.72, 5], [120, 1.35, 2, 1, 4], [70, 1.8, 2.6, 1.35, 3], [34, 2.6, 3.4, 1.9, 3], [24, 3, 3.8, 2.2, 2]] as const;
  return Object.fromEntries(SCALES.map((scale, k) => {
    const sprays = yewSprays(scale, steps[k + coarse]!).map(({ piece }) => ({ ...piece, penMm: undefined }));
    return [`${scale}`, [...wood().map((piece): Dressed => ({ ...piece, swatch: bark })), ...eggs(frames, solidsOf(ID, scale, YEW_MASS), scale === 500 ? 0.97 : 1).map((piece): Dressed => ({ ...piece, swatch: mass })), ...sprays.map((piece, i): Dressed => ({ ...piece, swatch: spray(lit(piece.at, HEART), i) }))]];
  }));
}
restyle(ID, {
  aquarell: styled(1, "sap-green", (l, i) => (l < 0 ? "neutral-tint" : i % 3 === 0 ? "sap-green-pale" : "sap-green"), "burnt-sienna"),
  futuristic: styled(0, "hull-deep", (l) => (l < 0 ? "hull" : l < 0.5 ? "visor" : "holo"), "hull"),
  goofy: styled(1, "grass", () => "grass", "shade"),
  manga: styled(0, "black", (l, i) => (l < 0.1 ? "black" : l < 0.55 && i % 2 === 0 ? "tone-dark" : "white"), "black"),
  retro: styled(0, "teal-flat", (l, i) => (l > 0.35 && i % 3 === 0 ? "mustard-flat" : "teal-flat"), "burnt-orange-flat"),
}, { en: "A broad dark dome of flat feathery sprays on a short bole, lighter towards the sky.", de: "Eine breite dunkle Kuppel aus flachen, fiedrigen Zweigen auf kurzem Stamm, zum Himmel hin heller." }, { en: "Built from the masses and sprays of the tree itself, so the seasons act on it alike.", de: "Aus den Massen und Zweigen des Baums selbst gebaut, sodass die Jahreszeiten gleich darauf wirken." });
await import("../m10/english-yew.ts");
