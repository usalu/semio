/** 🍌️ The seasons of the Japanese fibre banana (Musa basjoo): leaves that collapse brown in the first hard frost, a cigar leaf and small paddles in spring, entire leaves that grow one after the other to full size, the wind-torn crown of late summer, scorched margins in autumn.
 *
 * `node banana-plant.ts [out.json]`
 *
 * @see ./craft.ts — blades, organs in the order of growth, carried solids
 * @see https://www.rhs.org.uk/plants/banana/growing-guide — the year of a hardy banana
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season, StageBody } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { DOWN, GOLDEN, UP, add, axisSolid, census, cross, look, mul, part, readPlant, rnd, sway, tint, unit, writeSeason, type Dress, type Scale, type Vec } from "../kit/🟦️.ts";
import { blade, carried, collar, lump, orderedOrgans, printable, fitted } from "./craft.ts";
import { calendarTitles, swatchesOf } from "./common.ts";

const plant = readPlant("banana-plant", { wood: ["banana-pseudostem"], foliage: [] });
const AXIS: Vec = [-0.02, 0, 0];
/** 🍃️ The nine leaves from the oldest to the youngest: the order they unfold in. */
const LEAVES = ["r1", "l1", "r2", "r3", "l2", "r4", "l3", "l4", "r5"] as const;

/** 🌱️ The leaves of the asset as entire blades, each one organ on its lower bone, so that a leaf grows as a whole from its sheath. */
function entire(scale: Scale): VolumeSolid[] {
  const volume = plant.asset.volumes[`${scale}`];
  if (volume.status !== "authored") return [];
  return orderedOrgans(LEAVES.map((leaf) => volume.body.filter((s) => s.id.startsWith(`lf-${leaf}a-`) || s.id.startsWith(`lf-${leaf}b-`)).map((s) => carried(plant, s, `lf-${leaf}a`, s.id)).flatMap((s) => fitted(s, scale))).map((group) => [collar(group[0]!.bone, Math.max(0.12, 7 * printable(scale)), Math.max(0.03, 0.6 * printable(scale)), { material: "banana-leaf", tone: 0.5, prefix: "bn-collar" }, 1), ...group]), "bn-leaf");
}

/** 🥀️ The leaves after the first hard frost: the stalk snapped over the sheath, the blade folded and hanging limp against the pseudostem. */
function collapsed(scale: Scale): VolumeSolid[] {
  const count = scale === 500 ? 4 : 7;
  const dress: Dress = { material: "leaf-collapsed", tone: 0.36, prefix: "bn-limp" };
  return orderedOrgans(Array.from({ length: count }, (_x, i) => {
    const azimuth = 0.6 + i * GOLDEN;
    const out: Vec = [Math.cos(azimuth), 0, Math.sin(azimuth)];
    const side = cross(out, UP);
    const base = add(add(AXIS, mul(out, 0.045)), [0, 3.3 + 0.045 * i, 0]);
    const knee = add(base, add(mul(out, 0.2 + 0.06 * rnd(`limp/${i}/k`)), mul(UP, 0.12)));
    const hang = 1.05 + 0.5 * rnd(`limp/${i}/l`);
    const n = 10;
    const kink = 0.3 + 0.4 * rnd(`limp/${i}/kink`);
    const spine = Array.from({ length: n + 1 }, (_y, k) => {
      const t = k / n;
      const fold = t > kink ? (t - kink) * 0.22 * sway(`limp/${i}/fold`) : 0;
      return add(knee, add(mul(DOWN, 0.06 + hang * t), add(mul(out, 0.1 * Math.sin(Math.PI * t) - 0.12 * t + 0.045 * sway(`limp/${i}/${k}`)), mul(side, fold + 0.04 * sway(`limp/${i}/s/${k}`)))));
    });
    const wide = scale === 500 ? 0.16 : 0.125;
    const widths = spine.map((_y, k) => wide * (0.3 + 0.7 * Math.sin(Math.PI * Math.min(1, (k + 0.7) / (n + 0.4)))) * (0.62 + 0.5 * rnd(`limp/${i}/w/${k}`)));
    const twist = 1.1 * sway(`limp/${i}/twist`);
    const stalk = axisSolid(plant, "crown", [base, knee, spine[0]!, spine[1]!], [0.03, 0.024, 0.02, 0.018].map((r) => (scale === 500 ? r * 1.6 : r)), dress, 1);
    return [stalk, blade(plant, "crown", spine, widths, (k) => add(mul(side, Math.cos((twist * k) / n)), mul(out, Math.sin((twist * k) / n))), scale === 50 ? 0.012 : 0.025, dress, 2, { cup: 0.45 })];
  }), "bn-limp");
}

/** ❄️ Snow where something stands all year: a cap on the sheaths and on the two suckers. */
function snowCaps(scale: Scale): VolumeSolid[] {
  const dress: Dress = { material: "season-snow", tone: 0.97, prefix: "bn-snow" };
  const tops = ["crown-sheaths", "sk1-stem", "sk2-stem"].map((id) => plant.levels[scale].wood.find((w) => w.id === id)!).map((w) => ({ p: w.path[w.path.length - 1]!, r: w.radii[w.radii.length - 1]! }));
  const grown = scale === 500 ? 2.2 : scale === 200 ? 1.5 : 1;
  return tops.map((top, i) => lump(plant, "root-plate", add(top.p, mul(UP, 0.015)), [1, 0, 0], [Math.max(top.r * 1.5, 0.045) * grown, 0.035 * grown, Math.max(top.r * 1.4, 0.04) * grown], dress, i + 1, `snow/${i}`, 0.12));
}

const each = (make: (scale: Scale) => VolumeSolid[]) => ({ 50: make(50), 100: make(100), 200: make(200), 500: make(500) });

const parts = [
  part("entire-leaves", { en: "Entire young leaves", de: "Unversehrte junge Blätter" }, "base", 9, each(entire), { en: "The nine leaves of the plant without a tear, each one organ on its lower leaf bone: a leaf appears and grows as a whole from its sheath, the oldest first; a pointed collar at the joint fixes the point it grows from. The solids are those of the scale, so every scale keeps its own level of detail.", de: "Die neun Blätter der Pflanze ohne Riss, jedes ein Organ an seinem unteren Blattknochen: ein Blatt erscheint und wächst als Ganzes aus seiner Scheide, das älteste zuerst; ein spitzer Kragen am Gelenk legt den Punkt fest, aus dem es wächst. Die Körper sind die des Maßstabs, jeder Maßstab behält also seine Detailstufe." }, "leaves"),
  part("collapsed-leaves", { en: "Collapsed frosted leaves", de: "Zusammengefallene erfrorene Blätter" }, "base", 6, each(collapsed), { en: "Seven limp folded leaves of 1.1 to 1.6 m hanging from snapped stalks around the top of the pseudostem; four broader ones at 1:500, where a folded blade of 25 cm would fall below the 75 mm feature once foreshortened.", de: "Sieben schlaffe, gefaltete Blätter von 1,1 bis 1,6 m an geknickten Stielen um das obere Ende des Scheinstamms; vier breitere bei 1:500, wo eine gefaltete Spreite von 25 cm verkürzt unter das 75-mm-Merkmal fiele." }, "dead-leaves"),
  part("snow", { en: "Snow caps", de: "Schneehauben" }, "centre", 0.8, each(snowCaps), { en: "By the time snow falls the leaves have collapsed, so snow lies only where something stands all year: on the sheaths at the top of the pseudostem and on the two suckers. The caps are enlarged at 1:200 and 1:500 to stay printable.", de: "Wenn Schnee fällt, sind die Blätter zusammengefallen; Schnee liegt daher nur, wo ganzjährig etwas steht: auf den Scheiden am oberen Ende des Scheinstamms und auf den zwei Kindeln. Die Hauben sind bei 1:200 und 1:500 vergrößert, damit sie druckbar bleiben." }),
];

const T = calendarTitles("banana-plant");
const stage = (id: string, tissues: StageBody["tissues"], shown: StageBody["parts"], notes: StageBody["notes"], pose?: string): StageBody => ({ stage: id, title: T[id]!, tissues, parts: shown, ...(pose === undefined ? {} : { pose }), notes });
const GREEN = { pseudostem: look(1), sheaths: look(1), "dead-leaves": look(1) };

const season: Season = {
  asset: "banana-plant",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts authored by scripts/m13/banana-plant.ts on the rig of the asset. The pseudostem is shown as it overwinters in mild regions or wrapped; Musa basjoo rarely flowers in a temperate garden, so no inflorescence is modelled.", de: "Teile mit scripts/m13/banana-plant.ts auf dem Rig des Assets erstellt. Der Scheinstamm ist gezeigt, wie er in milden Lagen oder eingepackt überdauert; Musa basjoo kommt im gemäßigten Garten selten zum Blühen, ein Blütenstand ist daher nicht modelliert." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: plant.asset.summary.en, de: plant.asset.summary.de.replace("winterharten", "frostharten") },
  materials: [
    tint("leaf-fresh", { en: "Fresh light green young lamina", de: "Frisch hellgrüne junge Spreite" }, "#8fb04e"),
    tint("leaf-scorched", { en: "Frost-scorched yellow-brown lamina", de: "Vom Frost versengte gelbbraune Spreite" }, "#a8914d"),
    tint("leaf-collapsed", { en: "Collapsed brown leaf", de: "Zusammengefallenes braunes Blatt" }, "#7b6040"),
    tint("leaf-dry", { en: "Drought-yellowed lamina", de: "Trockenheitsvergilbte Spreite" }, "#9fa252"),
    tint("pseudostem-winter", { en: "Brown-green winter pseudostem", de: "Braungrüner Winter-Scheinstamm" }, "#7c7347", { emissivity: 0.95 }),
    tint("sheath-blackened", { en: "Frost-blackened sheath tops", de: "Frostgeschwärzte Scheidenenden" }, "#3d3528", { emissivity: 0.95 }),
    tint("season-snow", { en: "Snow", de: "Schnee" }, "#f3f6f9", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "banana-pseudostem": "#8a9a58", "banana-leaf": "#5f9140", "dead-banana-leaf": "#8a6a43" },
  tissues: [
    { id: "blades", title: { en: "Leaves of the mother plant", de: "Blätter der Mutterpflanze" }, materials: ["banana-leaf"], ids: ["lf-"], strokes: ["lf-"], pivot: "base" },
    { id: "cigar", title: { en: "Cigar leaf", de: "Zigarrenblatt" }, materials: ["banana-leaf"], ids: ["cigar-leaf"], pivot: "base" },
    { id: "sucker-leaves", title: { en: "Leaves of the suckers", de: "Blätter der Kindel" }, materials: ["banana-leaf"], ids: ["sa-", "sb-"], strokes: ["sa-", "sb-"], pivot: "base" },
    { id: "dead-leaves", title: { en: "Dead leaves on the pseudostem", de: "Tote Blätter am Scheinstamm" }, materials: ["dead-banana-leaf"], strokes: ["dl-"], pivot: "base" },
    { id: "pseudostem", title: { en: "Pseudostem and suckers", de: "Scheinstamm und Kindel" }, materials: ["banana-pseudostem"], ids: ["corm-collar", "pstem-", "sk"], strokes: ["pstem-"], pivot: "centre" },
    { id: "sheaths", title: { en: "Sheath tops", de: "Scheidenenden" }, materials: ["banana-pseudostem"], ids: ["crown-sheaths"], pivot: "base" },
  ],
  parts,
  stages: [
    stage("winter-dieback", { pseudostem: look(1, 1, "pseudostem-winter"), sheaths: look(1, 1, "sheath-blackened"), "dead-leaves": look(1), blades: look(0), cigar: look(0), "sucker-leaves": look(0) }, { "collapsed-leaves": look([1, 0.3]) }, { en: "The first hard frost has turned every leaf to brown pulp; they hang folded against the brown-green pseudostem and are cut off or rot away one after the other. The sheath tops are black.", de: "Der erste strenge Frost hat alle Blätter zu braunem Brei gemacht; sie hängen gefaltet am braungrünen Scheinstamm und werden nach und nach abgeschnitten oder verrotten. Die Scheidenenden sind schwarz." }),
    stage("regrowth", { pseudostem: look(1, 1, ["pseudostem-winter", "banana-pseudostem"]), sheaths: look(1, 1, ["sheath-blackened", "banana-pseudostem"]), "dead-leaves": look(1), blades: look(0), cigar: look(1, [0.25, 0.75], "leaf-fresh"), "sucker-leaves": look(1, 1, "leaf-fresh") }, { "entire-leaves": look([0.05, 0.34], [0.15, 0.42], "leaf-fresh"), "collapsed-leaves": look([0.3, 0]) }, { en: "The pseudostem greens again; a rolled cigar leaf pushes out of the sheaths and the first paddles of 35 cm to 1 m unroll, also on the suckers. The last brown remains go.", de: "Der Scheinstamm ergrünt wieder; ein gerolltes Zigarrenblatt schiebt aus den Scheiden, und die ersten Paddel von 35 cm bis 1 m rollen sich auf, auch an den Kindeln. Die letzten braunen Reste verschwinden." }),
    stage("leaf-unfolding", { ...GREEN, blades: look(0), cigar: look(1, [0.75, 1], "leaf-fresh"), "sucker-leaves": look(1, 1, ["leaf-fresh", "banana-leaf"]) }, { "entire-leaves": look([0.34, 1], [0.42, 1], "leaf-fresh") }, { en: "Leaf after leaf unrolls entire and fresh green, each larger than the one before, until nine stand in the crown.", de: "Blatt um Blatt entrollt sich unversehrt und frischgrün, jedes größer als das vorige, bis neun im Schopf stehen." }),
    stage("full-leaf", { ...GREEN, blades: look(0), cigar: look(1, 1, ["leaf-fresh", "banana-leaf"]), "sucker-leaves": look(1) }, { "entire-leaves": look(1, 1, ["leaf-fresh", "banana-leaf"]) }, { en: "The full crown darkens to its summer green while the blades fill out the last of their width; they are still whole.", de: "Der volle Schopf dunkelt zu seinem Sommergrün nach, während die Spreiten ihre letzte Breite erreichen; noch sind sie ganz." }),
    stage("wind-torn", { ...GREEN, blades: look(1), cigar: look(1), "sucker-leaves": look(1) }, {}, { en: "Wind has slit the blades along the veins into strips.", de: "Der Wind hat die Spreiten entlang der Adern in Streifen geschlitzt." }),
    stage("frost-scorched", { ...GREEN, blades: look(1, 1, ["banana-leaf", "leaf-scorched"]), cigar: look(1, [1, 0.8], ["banana-leaf", "leaf-scorched"]), "sucker-leaves": look(1, 1, ["banana-leaf", "leaf-scorched"]) }, {}, { en: "Cold nights yellow and brown the leaves from the margins and they hang limp, while the pseudostem stays green.", de: "Kalte Nächte lassen die Blätter vom Rand her vergilben und bräunen und schlaff hängen, während der Scheinstamm grün bleibt." }, "midday-wilt"),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Snow caps the sheaths and the suckers.", de: "Schnee liegt als Haube auf den Scheiden und den Kindeln." } },
    drought: { pose: "midday-wilt", tissues: { blades: { share: 1, size: 1, material: "leaf-dry" }, "sucker-leaves": { share: 1, size: 1, material: "leaf-dry" }, cigar: { share: 1, size: 0.85 } }, parts: [], notes: { en: "A thirsty banana yellows and stops pushing its cigar leaf.", de: "Eine durstige Banane vergilbt und schiebt ihr Zigarrenblatt nicht weiter." } },
    frost: { tissues: { blades: { share: 1, size: 1, material: "leaf-collapsed" }, "sucker-leaves": { share: 1, size: 1, material: "leaf-collapsed" }, cigar: { share: 1, size: 0.7, material: "sheath-blackened" }, sheaths: { share: 1, size: 1, material: "sheath-blackened" } }, parts: [], notes: { en: "Frost blackens the lamina within a night: the leaves turn brown and the cigar leaf dies back.", de: "Frost schwärzt die Spreite in einer Nacht: die Blätter werden braun, das Zigarrenblatt stirbt zurück." } },
  },
  swatches: swatchesOf(plant.id, plant.asset.materials.map((m) => m.id), {
    goofy: { "leaf-fresh": "grass", "leaf-scorched": "sunflower", "leaf-collapsed": "shade", "leaf-dry": "sunflower", "pseudostem-winter": "shade", "sheath-blackened": "ink", "season-snow": "cream" },
    aquarell: { "leaf-fresh": "sap-green-pale", "leaf-scorched": "yellow-ochre", "leaf-collapsed": "burnt-sienna", "leaf-dry": "yellow-ochre-pale", "pseudostem-winter": "burnt-sienna-pale", "sheath-blackened": "sepia", "season-snow": "paper" },
    manga: { "leaf-fresh": "white", "leaf-scorched": "tone-light", "leaf-collapsed": "tone-dark", "leaf-dry": "tone-light", "pseudostem-winter": "tone-light", "sheath-blackened": "black", "season-snow": "white" },
    futuristic: { "leaf-fresh": "holo", "leaf-scorched": "hull-lift", "leaf-collapsed": "hull", "leaf-dry": "hull-lift", "pseudostem-winter": "hull", "sheath-blackened": "hull-deep", "season-snow": "glow" },
    retro: { "leaf-fresh": "mustard-flat", "leaf-scorched": "mustard", "leaf-collapsed": "burnt-orange", "leaf-dry": "mustard", "pseudostem-winter": "burnt-orange", "sheath-blackened": "brown-black", "season-snow": "cream" },
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path.slice(-26), `${(written.bytes / 1024).toFixed(0)} kB`, JSON.stringify(census(plant, season, 50).map((c) => `${c.stage}:${c.total}`)));
