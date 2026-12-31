/** 🪴️ The seasons of the century plant (Agave americana): the glaucous rosette through rest, growth, turgor, drought and recharge in its colours, the leaves that unfold from the spear in spring, the lowest leaves drying, and snow.
 *
 * `node agave.ts [--out <file>]`
 *
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/agave/🌱️habitat/🔣️.json — the calendar and its sources (Nobel 1988)
 */
import type { Slug, Vector2, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season, StageBody } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { SCALES, UP, add, facing, local, look, mul, readPlant, rnd, tint, unit, world, type Scale, type Vec } from "../kit/🟦️.ts";
import { swatched, around, egg, partOf, q, save, stageTitles, v3, type Paint } from "./lib.ts";

const plant = readPlant("agave");
const pad = (n: number): string => String(n).padStart(2, "0");
const LOWEST = [1, 2, 3, 4].map((n) => `leaf-${pad(n)}-`);
const REST = [...Array.from({ length: 24 }, (_, i) => `leaf-${pad(i + 5)}-`), "spear"];
const spear = plant.frames.spear!;

//#region 🌱️ Leaves unfolding from the spear
const YOUNG: Paint = { material: "agave-leaf-young", tone: 0.62 };
/** 🗡️ The outline of an agave leaf [z, x], 1 long: narrowed above the base, widest at mid-leaf, drawn out to the spine. */
const BLADE: Vector2[] = (() => {
  const half = (t: number): number => 0.058 + 0.03 * Math.sin(Math.PI * Math.min(1, t / 0.9)) ** 1.3 - 0.012 * Math.exp(-(((t - 0.14) / 0.1) ** 2));
  const side = Array.from({ length: 11 }, (_, i) => i / 11).map((t) => [q(half(t) * (1 - t ** 5)), q(t)] as Vector2);
  return [...side, [0, 1] as Vector2, ...side.reverse().map(([z, x]) => [-z, x] as Vector2)];
})();

function unfolding(scale: Scale): VolumeSolid[] {
  const thick = scale === 500 ? 0.06 : scale === 200 ? 0.04 : 0.022;
  return [0, 1, 2].map((k): VolumeSolid => {
    const side = around(spear.u, 2.4 * k + 0.9);
    const dir = unit(add(spear.u, mul(side, 0.2 + 0.09 * k)));
    const length = 0.98 - 0.07 * k + 0.04 * rnd(`unfolding/${k}`);
    return { id: `unfolding-${k + 1}`, kind: "extrude", bone: "spear", material: YOUNG.material, role: "body", tone: YOUNG.tone, plane: "zx", profile: BLADE.map(([z, x]) => [q(z * length * (scale === 500 ? 1.3 : 1)), q(x * length)] as Vector2), from: q(-thick / 2), to: q(thick / 2), transform: { translation: v3(local(spear, add(world(spear, [0.02, 0, 0]), mul(side, 0.045)))), rotation: facing(spear, dir, side) } };
  });
}
//#endregion

//#region ❄️ Snow
const SNOW: Paint = { material: "agave-snow", tone: 0.98 };
function snow(scale: Scale): VolumeSolid[] {
  const mound = egg(plant, "snow-heart", { bone: "spear", at: [0.07, 0, 0], dir: [1, 0, 0] }, [scale === 500 ? 0.07 : 0.05, 0.17, 0.17], 0, SNOW);
  const pillows = Array.from({ length: scale >= 200 ? 6 : 12 }, (_, i): VolumeSolid => {
    const n = scale >= 200 ? 6 + 2 * i : 5 + i;
    const bone = `leaf-${pad(n)}-a`;
    const frame = plant.frames[bone]!;
    const length = plant.asset.rig.bones.find((b) => b.id === bone)!.lengthM;
    const at: Vec = add(add(frame.o, mul(frame.u, length * (0.45 + 0.25 * rnd(`${bone}/snow`)))), mul(UP, 0.02));
    return egg(plant, `snow-leaf-${pad(n)}`, { bone, at: local(frame, at), dir: [1, 0, 0] }, [0.17, scale === 500 ? 0.06 : 0.03, scale === 500 ? 0.07 : 0.055], 0, SNOW);
  });
  return [mound, ...pillows];
}
//#endregion

//#region 📄️ The file
const text = (en: string, de: string) => ({ en, de });
const titles = stageTitles(plant);
type Material = Slug | readonly [Slug, Slug];
const stage = (id: Slug, leaves: Material, lowest: Material, girth: number | readonly number[], parts: StageBody["parts"], notes: StageBody["notes"], pose?: Slug): StageBody => ({ stage: id, title: titles[id]!, tissues: { leaves: { ...look(1, 1, leaves), girth }, "leaves-lowest": { ...look(1, 1, lowest), girth }, caudex: look(1, 1) }, parts, ...(pose === undefined ? {} : { pose }), notes });
const every = (make: (scale: Scale) => VolumeSolid[]) => Object.fromEntries(SCALES.map((s) => [s, make(s)]));

const season: Season = {
  asset: "agave",
  provenance: { author: "Semio staffage content (seasons, m14)", method: "handcrafted", created: "2026-12-30", notes: text("An agave shows its year in the water of its leaves. The leaves change girth with their store and the late-summer drought is shown in the infolded pose of the plant, frost in its sagging one: powdery blue-grey and thick when turgid, thin, yellowish and dull in drought, the four lowest leaves drying yellow-brown. Three leaves unfold from the spear in spring.", "Eine Agave zeigt ihr Jahr im Wasser ihrer Blätter. Die Blätter ändern ihre Dicke mit dem Vorrat, die Spätsommertrockenheit zeigt sich in der eingefalteten Pose des Gewächses, Frost in der durchhängenden: bereift blaugrau und dick im prallen Zustand, dünn, gelblich und stumpf in der Trockenheit, die vier untersten Blätter gelbbraun eintrocknend. Im Frühling entfalten sich drei Blätter aus dem Speer.") },
  poses: { "summer-turgid": text("Calm", "Windstill"), "night-stomata-open": text("Night, stomata open (CAM)", "Nacht, Spaltöffnungen offen (CAM)"), "fresh-breeze": text("Fresh breeze", "Frische Brise") },
  materials: [
    tint("agave-leaf-winter", text("Leaf at rest, dull grey-green", "Blatt in Ruhe, stumpf graugrün"), "#87948a", { emissivity: 0.97 }),
    tint("agave-leaf-drought", text("Thirsty leaf, yellowish grey", "Durstiges Blatt, gelblich grau"), "#9ba183", { emissivity: 0.97 }),
    tint("agave-leaf-drying", text("Lowest leaf drying, yellow-brown", "Unterstes Blatt eintrocknend, gelbbraun"), "#ae9a66", { emissivity: 0.96 }),
    tint("agave-leaf-frost", text("Frosted leaf, limp grey-brown", "Blatt nach Frost, schlaff graubraun"), "#8c8773", { emissivity: 0.97 }),
    tint("agave-leaf-young", text("Leaf fresh from the spear, pale blue-green", "Blatt frisch aus dem Speer, blass blaugrün"), "#a9c1ad"),
    tint("agave-snow", text("Snow", "Schnee"), "#f3f5f6", { emissivity: 0.98, solarAbsorptivity: 0.15 }),
  ],
  colours: { "agave-leaf": "#86a198", "agave-caudex": "#7e6f59" },
  tissues: [
    { id: "leaves-lowest", title: text("Lowest leaves", "Unterste Blätter"), materials: ["agave-leaf"], ids: LOWEST, strokes: LOWEST, pivot: "base" },
    { id: "leaves", title: text("Leaves and spear", "Blätter und Speer"), materials: ["agave-leaf"], ids: REST, strokes: REST, pivot: "base" },
    { id: "caudex", title: text("Caudex", "Stammknolle"), materials: ["agave-caudex"], pivot: "base" },
  ],
  parts: [
    partOf("unfolding-leaves", text("Leaves unfolding from the spear", "Blätter, die sich vom Speer lösen"), "base", 4, every(unfolding), text("Three leaves of about 0.9 m standing 12 to 22 degrees off the spear, at every scale; the pale tooth imprints on their faces are below the printable feature.", "Drei Blätter von etwa 0,9 m, 12 bis 22 Grad vom Speer abstehend, in jedem Massstab; die blassen Zahnabdrücke auf ihren Flächen liegen unter dem druckbaren Mass."), { region: "leaves-erect" }),
    partOf("snow", text("Snow in the rosette", "Schnee in der Rosette"), "base", 6, every(snow), text("A mound round the foot of the spear and pillows in the channels of twelve leaves, six at 1:200 and 1:500.", "Ein Haufen um den Fuss des Speers und Polster in den Rinnen von zwölf Blättern, sechs in 1:200 und 1:500."), { region: "leaves-spreading" }),
  ],
  stages: [
    stage("winter-rest", ["agave-leaf", "agave-leaf-winter"], "agave-leaf-winter", [0.97, 0.93], {}, text("The rosette rests, its leaves a little leaner and dull after cold.", "Die Rosette ruht, ihre Blätter nach Kälte etwas schlanker und stumpf.")),
    stage("spring-growth", ["agave-leaf-winter", "agave-leaf"], ["agave-leaf-winter", "agave-leaf"], [0.93, 1], { "unfolding-leaves": look([0.34, 1], [0.7, 1]) }, text("The spear lengthens and its outermost leaves come away, pale where they lay pressed.", "Der Speer streckt sich und seine äussersten Blätter lösen sich, blass, wo sie angepresst lagen.")),
    stage("summer-turgid", "agave-leaf", "agave-leaf", 1, { "unfolding-leaves": look([1, 0], 1, ["agave-leaf-young", "agave-leaf"]) }, text("All leaves thick, firm and powdery blue-grey; the new ones join the rosette.", "Alle Blätter dick, fest und bereift blaugrau; die neuen reihen sich in die Rosette ein.")),
    stage("drought-infolded", ["agave-leaf", "agave-leaf-drought"], ["agave-leaf", "agave-leaf-drying"], [0.92, 0.8], {}, text("The store is spent: the leaves thin, fold in about the heart, dull and yellow; the lowest dry.", "Der Vorrat ist verbraucht: die Blätter werden dünn, falten sich um das Herz, werden stumpf und gelblich; die untersten trocknen ein."), "drought-infolded"),
    stage("autumn-recharge", ["agave-leaf-drought", "agave-leaf"], ["agave-leaf-drying", "agave-leaf-winter"], [0.9, 1, 0.97], {}, text("After the rains the leaves swell smooth and blue-grey again.", "Nach dem Regen schwellen die Blätter wieder glatt und blaugrau.")),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: text("Snow gathers in the heart and in the channels of the leaves.", "Schnee sammelt sich im Herz und in den Rinnen der Blätter.") },
    drought: { pose: "drought-infolded", tissues: { leaves: { share: 1, size: 1, girth: 0.85, material: "agave-leaf-drought" }, "leaves-lowest": { share: 1, size: 1, girth: 0.85, material: "agave-leaf-drying" } }, parts: [], notes: text("The leaves thin and yellow, the lowest dry.", "Die Blätter werden dünn und gelblich, die untersten trocknen ein.") },
    frost: { pose: "frost-sag", tissues: { leaves: { share: 1, size: 1, material: "agave-leaf-frost" }, "leaves-lowest": { share: 1, size: 1, material: "agave-leaf-frost" } }, parts: [], notes: text("Hard frost leaves the leaves limp and grey-brown.", "Starker Frost lässt die Blätter schlaff und graubraun zurück.") },
  },
  swatches: swatched({ "agave-leaf": "green", "agave-caudex": "brown", "agave-leaf-winter": "green", "agave-leaf-drought": "dry", "agave-leaf-drying": "yellow", "agave-leaf-frost": "brown", "agave-leaf-young": "young", "agave-snow": "white" }),
};
save(plant, season);
//#endregion
