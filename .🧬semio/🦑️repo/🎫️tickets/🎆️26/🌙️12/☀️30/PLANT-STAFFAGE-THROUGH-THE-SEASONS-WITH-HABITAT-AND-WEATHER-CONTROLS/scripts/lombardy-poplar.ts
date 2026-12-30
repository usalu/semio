/** 🌳️ The seasons of the Lombardy poplar (Populus nigra 'Italica'): `node lombardy-poplar.ts [out.json]` writes `🗂️catalog/🌳️vegetation/lombardy-poplar/🍂️season/🔣️.json`.
 *
 * Winter habit: every branch and every twig stands steeply upright against the stem, a narrow bare broom of grey-brown limbs and ochre-yellow shoots; a male clone, so crimson catkins hang in the upper column before the leaves and there is no fruit; butter yellow in autumn.
 *
 * @see ./kit/🟦️.ts — the kit
 * @see ./m04/tube.ts — true axes of the baked limbs
 * @see https://en.wikipedia.org/wiki/Populus_nigra — Wikipedia, Populus nigra
 * @see https://www.naturadb.de/pflanzen/populus-nigra-italica/ — NaturaDB, Pyramiden-Pappel
 */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { catkins, census, ends, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "./kit/🟦️.ts";
import { lot, scatter, tissueOf, tufts } from "./f04/lib.ts";
import { swatches } from "./m04/swatch.ts";
import { withTubes } from "./m04/tube.ts";

const plant = withTubes(readPlant("lombardy-poplar"));
const each = <T>(make: (s: Scale) => T): Record<Scale, T> => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as unknown as Record<Scale, T>;
const limbs = (w: { readonly id: string }): boolean => !/^(root|trunk)/u.test(w.id);

const habit: Habit = { seed: "poplar", spacingM: 0.3, stepM: 0.14, killM: 0.15, inertia: 0.9, light: 0.55, hostRadiusM: 0.06, tipRadiusM: 0.005, maxLengthM: 1.5, reachM: 0.7, coneDeg: 55, turnDeg: 6, forkDeg: 28, slender: 50, lateralShare: 0.55, tip: "straight", lofts: 230, minLengthM: 0.35, sections: 5 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.38, stepM: 0.18, killM: 0.2, tipRadiusM: 0.01, lofts: 120, minLengthM: 0.5 },
  200: { ...habit, spacingM: 0.5, stepM: 0.24, killM: 0.26, tipRadiusM: 0.02, reachM: 1, lofts: 70, minLengthM: 0.6, sections: 4 },
  500: { ...habit, spacingM: 0.9, stepM: 0.4, killM: 0.5, tipRadiusM: 0.05, reachM: 1.4, maxLengthM: 2.4, hostRadiusM: 0.14, lofts: 28, minLengthM: 0.8, sections: 4 },
};
const grown = each((s) => grow(plant, s, habits[s], { from: limbs }));
const forked: Record<Scale, Twig[]> = {
  50: ends(plant, 50, grown[50], { seed: "poplar", phyllotaxis: "alternate", divergenceDeg: 144, nodes: 2, everyM: 0.24, angleDeg: 22, lengthM: 0.42, radiusM: 0.005, lift: 0.25, keep: 0.6 }),
  100: ends(plant, 100, grown[100], { seed: "poplar", phyllotaxis: "alternate", divergenceDeg: 144, nodes: 1, everyM: 0.35, angleDeg: 22, lengthM: 0.5, radiusM: 0.01, lift: 0.25, keep: 0.6 }),
  200: [], 500: [],
};
const twigs = each((s) => [...grown[s], ...forked[s]]);
const thin = [...new Set(SCALES.flatMap((s) => plant.levels[s].wood.map((w) => w.id).filter((id) => /-t\d+$/u.test(id)).map((id) => id.replace(/\d+$/u, ""))))].sort();

const ochre = { material: "poplar-twig", tone: 0.5, prefix: "twig" };
const scales = { material: "poplar-catkin-bud", tone: 0.36 };
const crimson = { material: "poplar-catkin", tone: 0.4 };
const young = { material: "poplar-leaf-young", tone: 0.64 };
const fallen = { material: "poplar-litter", tone: 0.74 };
const white = { material: "poplar-snow", tone: 0.96 };

const shootEnds = (s: Scale) => tips(plant, twigs[s]);
const catkinEnds = (s: Scale) => take(shootEnds(s), { 50: 230, 100: 80, 200: 40, 500: 0 }[s], "exposure");
const leafSites = (s: Scale) => (s === 50 ? take([...shootEnds(50), ...nodes(plant, twigs[50], { everyM: 0.34, phyllotaxis: "alternate", divergenceDeg: 144, angleDeg: 28, from: 0.35, to: 0.92 })], 520, "chance", { seed: "tuft" }) : s === 500 ? shootEnds(500) : take(shootEnds(s), s === 100 ? 190 : 70, "chance", { seed: "tuft" }));

const parts = [
  part("twigs", { en: "Upright ochre shoots", de: "Aufrechte, ockergelbe Triebe" }, "base", 60, {
    50: twigSolids(plant, twigs[50], ochre), 100: twigSolids(plant, twigs[100], ochre), 200: twigSolids(plant, twigs[200], ochre), 500: twigSolids(plant, twigs[500], ochre),
  }, { en: "1:50: from the limbs and twigs of the plant steep shoots into every leaf mass, each with up to two side shoots pressed to it at 22 degrees, at the printable 10 mm; 1:100: fewer shoots of 20 mm with one side shoot; 1:200: seventy shoots of 40 mm; 1:500: 28 shoots of 10 cm that keep the broom of the bare column closed.", de: "1:50: von den Ästen und Zweigen der Pflanze steile Triebe in jede Laubmasse, jeder mit bis zu zwei im Winkel von 22 Grad angelegten Seitentrieben, in den druckbaren 10 mm; 1:100: weniger Triebe von 20 mm mit einem Seitentrieb; 1:200: siebzig Triebe von 40 mm; 1:500: 28 Triebe von 10 cm, die den Besen der kahlen Säule geschlossen halten." }, "branch-bark"),
  part("catkin-buds", { en: "Catkins pushing out of their bud scales", de: "Kätzchen, die aus ihren Knospenschuppen schieben" }, "base", 0.5, {
    50: catkins(plant, 50, catkinEnds(50), { ...scales, prefix: "catkin-bud", lengthM: 0.034, widthM: 0.0104, count: 3, hang: 0.5, fanDeg: 30 }),
    100: catkins(plant, 100, catkinEnds(100), { ...scales, prefix: "catkin-bud", lengthM: 0.042, widthM: 0.0206, count: 1, hang: 0.6 }),
    200: catkins(plant, 200, catkinEnds(200), { ...scales, prefix: "catkin-bud", lengthM: 0.07, widthM: 0.041, count: 1, hang: 0.7 }),
  }, { en: "The flower buds of late winter at the places of the later catkins, drawn at their own size so that nothing has to be resized on the twig: 1:50: three of 34 by 10 mm at 230 shoot ends; 1:100: one body of 42 by 21 mm at 80; 1:200: one of 7 by 4 cm at 40; 1:500: below the printable feature.", de: "Die Blütenknospen des Spätwinters an den Stellen der späteren Kätzchen, in eigener Größe gezeichnet, damit am Zweig nichts in der Größe verändert werden muss: 1:50: drei von 34 auf 10 mm an 230 Triebenden; 1:100: ein Körper von 42 auf 21 mm an 80; 1:200: einer von 7 auf 4 cm an 40; 1:500: unter der druckbaren Größe." }),
  part("catkins", { en: "Crimson male catkins in the upper column", de: "Karminrote männliche Kätzchen in der oberen Säule" }, "base", 2, {
    50: catkins(plant, 50, catkinEnds(50), { ...crimson, prefix: "catkin", lengthM: 0.09, widthM: 0.02, count: 5, hang: 0.85, fanDeg: 28 }),
    100: catkins(plant, 100, catkinEnds(100), { ...crimson, prefix: "catkin", lengthM: 0.08, widthM: 0.022, count: 1, hang: 0.95 }),
    200: catkins(plant, 200, catkinEnds(200), { ...crimson, prefix: "catkin", lengthM: 0.12, widthM: 0.044, count: 1, hang: 1 }),
  }, { en: "1:50: fives of hanging catkins of 9 by 2 cm (true 5 to 8 cm by 1 cm, drawn stouter to read) at the 230 most exposed shoot ends, that is in the upper half of the column; 1:100: one body of 80 by 22 mm each; 1:200: forty bodies of 12 by 4.4 cm; 1:500: below the printable feature. They are never resized: catkin after catkin takes the place of its bud.", de: "1:50: je fünf hängende Kätzchen von 9 auf 2 cm (wahr 5 bis 8 cm auf 1 cm, kräftiger gezeichnet, damit sie lesbar sind) an den 230 freiesten Triebenden, also in der oberen Hälfte der Säule; 1:100: je ein Körper von 80 auf 22 mm; 1:200: vierzig Körper von 12 auf 4,4 cm; 1:500: unter der druckbaren Größe. Sie werden nie in der Größe verändert: Kätzchen um Kätzchen tritt an die Stelle seiner Knospe." }),
  ...([["leaf-buds", 0.3, { en: "Opening leaf buds", de: "Aufbrechende Blattknospen" }], ["leaf-sprouts", 0.6, { en: "Half-grown tufts of young leaves", de: "Halb ausgewachsene Büschel junger Blätter" }], ["leaf-tufts", 1, { en: "Tufts of diamond-shaped leaves at the shoot ends", de: "Büschel rautenförmiger Blätter an den Triebenden" }]] as const).map(([id, grown, title]) => part(id, title, "base", 14 * grown, {
    50: tufts(plant, 50, leafSites(50), { ...young, prefix: id, lengthM: 0.3 * grown, widthM: 0.17 * grown }),
    100: tufts(plant, 100, leafSites(100), { ...young, prefix: id, lengthM: 0.38 * grown, widthM: 0.22 * grown }),
    200: tufts(plant, 200, leafSites(200), { ...young, prefix: id, lengthM: 0.46 * grown, widthM: 0.28 * grown }),
    500: tufts(plant, 500, leafSites(500), { ...young, prefix: id, lengthM: 0.85 * grown, widthM: 0.5 * grown }),
  }, { en: `The long-stalked leaves of a shoot end as one upright body (a leaf of 2 to 8 cm is 0.4 to 1.6 mm on paper; the tuft is what reads on a column of 22 m), here at ${Math.round(grown * 100)} % of its full size; the three sizes take each other's place tuft by tuft, none is resized on its twig. 1:50: ${Math.round(30 * grown)} by ${Math.round(17 * grown)} cm at 520 shoot ends and nodes behind them; 1:100: ${Math.round(38 * grown)} cm at 190 shoot ends; 1:200: ${Math.round(46 * grown)} cm at 70; 1:500: ${Math.round(85 * grown)} cm at every shoot end.`, de: `Die lang gestielten Blätter eines Triebendes als ein aufrechter Körper (ein Blatt von 2 bis 8 cm misst auf dem Papier 0,4 bis 1,6 mm; lesbar ist an einer Säule von 22 m das Büschel), hier in ${Math.round(grown * 100)} % seiner vollen Größe; die drei Größen lösen einander Büschel um Büschel ab, keines wird am Zweig in der Größe verändert. 1:50: ${Math.round(30 * grown)} auf ${Math.round(17 * grown)} cm an 520 Triebenden und Knoten dahinter; 1:100: ${Math.round(38 * grown)} cm an 190 Triebenden; 1:200: ${Math.round(46 * grown)} cm an 70; 1:500: ${Math.round(85 * grown)} cm an jedem Triebende.` }, "leaf-crown")),
  part("litter", { en: "Fallen leaves around the foot", de: "Falllaub um den Fuß" }, "centre", 22, {
    50: scatter(plant, 50, { ...fallen, prefix: "litter", radiusM: 4.2, handfuls: 170, leafM: 0.075, widthM: 0.06 }),
    100: scatter(plant, 100, { ...fallen, prefix: "litter", radiusM: 4.2, handfuls: 90, leafM: 0.11, widthM: 0.085 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 3.8, rings: 6, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 4, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 170 loose handfuls of two to five leaves of 75 mm, spread wider than the narrow column; 1:100: 90 handfuls, drawn 11 cm; 1:200: six patches; 1:500: one disc.", de: "1:50: 170 lose Handvoll von je zwei bis fünf Blättern von 75 mm, weiter gestreut als die schmale Säule; 1:100: 90 Handvoll, 11 cm gezeichnet; 1:200: sechs Flecken; 1:500: eine Scheibe." }),
  part("snow", { en: "Snow in the forks and on the few flatter stretches", de: "Schnee in den Astgabeln und auf den wenigen flacheren Abschnitten" }, "centre", 25, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: plant.levels[50].wood.filter(limbs), depthM: 0.04, minRadiusM: 0.012, maxSlopeDeg: 62 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: plant.levels[100].wood.filter(limbs), depthM: 0.05, minRadiusM: 0.014, maxSlopeDeg: 62 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: plant.levels[200].wood.filter(limbs), depthM: 0.06, minRadiusM: 0.02, maxSlopeDeg: 62 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: plant.levels[500].wood.filter(limbs), depthM: 0.1, minRadiusM: 0.03, maxSlopeDeg: 62 }),
  }, { en: "All scales: the steep limbs shed snow; a ridge lies only where a limb leaves the stem flatter than 62 degrees.", de: "Alle Maßstäbe: Die steilen Äste werfen den Schnee ab; ein Grat liegt nur dort, wo ein Ast flacher als 62 Grad vom Stamm abgeht." }),
];

const yellowish = look(1, 1, "poplar-twig");
const high = new Set(SCALES.flatMap((s) => plant.levels[s].masses.filter((m) => m.centre[1] > plant.crown.base + 0.64 * (plant.crown.top - plant.crown.base)).map((m) => m.id)));
const column = <T>(top: T, early: T = top, late: T = early) => ({ "leaves-top": top, "leaves-early": early, "leaves-late": late, "thin-twigs": yellowish });
const season: Season = {
  asset: "lombardy-poplar",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Shoots grown with the season kit from the true axes of the baked limbs into the leaf masses, organs placed and sized after descriptions of Populus nigra 'Italica' (sources in the ticket report).", de: "Triebe mit dem Jahreszeiten-Baukasten aus den wahren Achsen der Äste in die Laubmassen gewachsen, Organe nach Beschreibungen von Populus nigra 'Italica' gesetzt und bemessen (Quellen im Ticketbericht)." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A mature Lombardy poplar (Populus nigra 'Italica'): a single straight stem carrying steeply ascending, fastigiate branches in tiers that form a narrow, flame-shaped column down to about 3 m above the ground.", de: "Eine ausgewachsene Pyramidenpappel (Populus nigra 'Italica'): ein einzelner, gerader Stamm mit steil aufsteigenden, säulenförmigen Ästen in Stufen, die eine schmale, flammenförmige Säule bis etwa 3 m über dem Boden bilden." },
  materials: [
    tint("poplar-twig", { en: "Ochre-yellow, glossy shoots", de: "Ockergelbe, glänzende Triebe" }, "#a8935a", { emissivity: 0.95 }),
    tint("poplar-catkin", { en: "Crimson anthers of the male catkins", de: "Karminrote Staubbeutel der männlichen Kätzchen" }, "#9c3a45"),
    tint("poplar-catkin-bud", { en: "Catkins pushing out of red-brown bud scales", de: "Kätzchen, die aus rotbraunen Knospenschuppen schieben" }, "#7a4a3c"),
    tint("poplar-catkin-spent", { en: "Spent brown catkins", de: "Verblühte, braune Kätzchen" }, "#7d5b45"),
    tint("poplar-leaf-young", { en: "Sticky bronze young leaves", de: "Klebrige, bronzefarbene junge Blätter" }, "#a39a55"),
    tint("poplar-leaf-fresh", { en: "Yellow-green fresh leaves", de: "Gelbgrüne, frische Blätter" }, "#8fb04e"),
    tint("poplar-leaf-lime", { en: "Leaves turning, light lime green", de: "Umfärbende Blätter, helles Limettengrün" }, "#b4c64c"),
    tint("poplar-leaf-autumn", { en: "Butter-yellow autumn leaves", de: "Buttergelbe Herbstblätter" }, "#dcc24e"),
    tint("poplar-leaf-gold", { en: "Golden-yellow autumn leaves", de: "Goldgelbe Herbstblätter" }, "#d3b244"),
    tint("poplar-leaf-turning", { en: "Leaves turning, yellow-green", de: "Umfärbende, gelbgrüne Blätter" }, "#a9b44c"),
    tint("poplar-leaf-last", { en: "Last yellow-brown leaves", de: "Letzte, gelbbraune Blätter" }, "#b39448"),
    tint("poplar-leaf-dry", { en: "Leaves yellowing in drought", de: "Bei Trockenheit vergilbende Blätter" }, "#b3aa55"),
    tint("poplar-leaf-frost", { en: "Young leaves blackened by late frost", de: "Vom Spätfrost geschwärzte junge Blätter" }, "#4a4332"),
    tint("poplar-litter", { en: "Fallen leaves, yellow to brown", de: "Falllaub, gelb bis braun" }, "#c2a24c"),
    tint("poplar-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "poplar-bark": "#75706a", "poplar-leaf": "#4f8040", "poplar-wood": "#dccfae" },
  tissues: [
    tissueOf(plant, "leaves-top", { en: "Leaf masses of the top third, turning first", de: "Laubmassen des oberen Drittels, die zuerst färben" }, ["poplar-leaf"], (id) => high.has(id)),
    tissueOf(plant, "leaves-early", { en: "Leaf masses below that turn early", de: "Laubmassen darunter, die früh färben" }, ["poplar-leaf"], (id) => !high.has(id) && lot("poplar", id, 2) === 0),
    tissueOf(plant, "leaves-late", { en: "Leaf masses below that stay green longest", de: "Laubmassen darunter, die am längsten grün bleiben" }, ["poplar-leaf"], (id) => !high.has(id) && lot("poplar", id, 2) === 1),
    { id: "thin-twigs", title: { en: "Thin twigs of the plant, still ochre", de: "Dünne Zweige der Pflanze, noch ockergelb" }, materials: ["poplar-bark"], ids: thin, pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", column(look(0)), { twigs: look(1), litter: look([0.7, 0]), "catkin-buds": look([0, 0.3]) }, { en: "Narrow bare broom of steep grey-brown limbs and ochre shoots.", de: "Schmaler, kahler Besen aus steilen graubraunen Ästen und ockergelben Trieben." }),
    stage(plant, "flowering", column(look(0)), { twigs: look(1), "catkin-buds": look([0.3, 1, 0.3, 0, 0]), catkins: look([0, 0.2, 0.9, 1, 1]), "leaf-buds": look([0, 0, 0, 0.3], 1, "poplar-leaf-young") }, { en: "Crimson catkins hang from the shoot ends of the upper column.", de: "Karminrote Kätzchen hängen an den Triebenden der oberen Säule." }),
    stage(plant, "leaf-out", column(look([0, 0, 0, 0.6, 1], [0.5, 0.5, 0.5, 0.75, 0.9], ["poplar-leaf-young", "poplar-leaf-fresh"]), look([0, 0, 0, 0.7, 1], [0.5, 0.5, 0.5, 0.75, 0.9], ["poplar-leaf-young", "poplar-leaf-fresh"]), look([0, 0, 0, 0.5, 1], [0.5, 0.5, 0.5, 0.75, 0.9], ["poplar-leaf-young", "poplar-leaf-fresh"])), { twigs: look(1), catkins: look([1, 0.3, 0], 1, ["poplar-catkin", "poplar-catkin-spent"]), "leaf-buds": look([0.3, 1, 0.4, 0, 0], 1, "poplar-leaf-young"), "leaf-sprouts": look([0, 0.3, 1, 0.5, 0], 1, ["poplar-leaf-young", "poplar-leaf-fresh"]), "leaf-tufts": look([0, 0, 0.2, 0.9, 0.8], 1, ["poplar-leaf-young", "poplar-leaf-fresh"]) }, { en: "Bronze, sticky young leaves in small tufts at every shoot end, which close into the flame at the end; the catkins fall.", de: "Bronzefarbene, klebrige junge Blätter in kleinen Büscheln an jedem Triebende, die sich am Ende zur Flamme schließen; die Kätzchen fallen." }),
    stage(plant, "full-leaf", column(look(1, [0.9, 1], ["poplar-leaf-fresh", "poplar-leaf"])), { twigs: look(1), "leaf-tufts": look([0.8, 0.5], 1, ["poplar-leaf-fresh", "poplar-leaf"]) }, { en: "Dense narrow flame of glossy green.", de: "Dichte, schmale Flamme aus glänzendem Grün." }),
    stage(plant, "autumn-colour", column(look([1, 0.95, 0.8], 1, ["poplar-leaf", "poplar-leaf-lime", "poplar-leaf-autumn", "poplar-leaf-autumn"]), look([1, 0.9], 1, ["poplar-leaf", "poplar-leaf", "poplar-leaf-lime", "poplar-leaf-autumn", "poplar-leaf-gold"]), look(1, 1, ["poplar-leaf", "poplar-leaf", "poplar-leaf", "poplar-leaf-turning"])), { twigs: look(1), "leaf-tufts": look(0.5, 1, ["poplar-leaf", "poplar-leaf-lime", "poplar-leaf-autumn"]), litter: look([0, 0.25]) }, { en: "Butter yellow from the top down, mass by mass, while others are still yellow-green.", de: "Buttergelb vom Wipfel abwärts, Masse um Masse, während andere noch gelbgrün sind." }),
    stage(plant, "leaf-fall", column(look([0.8, 0.3, 0.05, 0], [1, 0.9], ["poplar-leaf-autumn", "poplar-leaf-last"]), look([0.9, 0.5, 0.15, 0], [1, 0.9], ["poplar-leaf-gold", "poplar-leaf-last"]), look([1, 0.7, 0.3, 0], [1, 0.9], ["poplar-leaf-turning", "poplar-leaf-lime", "poplar-leaf-autumn", "poplar-leaf-autumn"])), { twigs: look(1), "leaf-tufts": look([0.5, 0.5, 0.3, 0], 1, ["poplar-leaf-autumn", "poplar-leaf-last"]), litter: look([0.25, 0.7]) }, { en: "The column thins from the top; yellow to brown leaves fall, the bare limbs show.", de: "Die Säule lichtet sich vom Wipfel her; gelbe bis braune Blätter fallen, die kahlen Äste werden sichtbar." }),
  ],
  weather: {
    snow: { tissues: { "leaves-top": { share: 1, size: 1, material: "poplar-snow" }, "leaves-early": { share: 1, size: 1, material: "poplar-snow" }, "leaves-late": { share: 1, size: 1, material: "poplar-snow" } }, parts: ["snow"], notes: { en: "The steep limbs hold little snow; leaves, where there are any, whiten.", de: "Die steilen Äste halten wenig Schnee; Laub, wo vorhanden, wird weiß." } },
    drought: { tissues: { "leaves-top": { share: 0.8, size: 0.95, material: "poplar-leaf-dry" }, "leaves-early": { share: 0.4, size: 0.95, material: "poplar-leaf-autumn" }, "leaves-late": { share: 0.7, size: 0.95, material: "poplar-leaf-dry" } }, parts: [], notes: { en: "Leaves yellow and fall in midsummer, the inner and lower ones first.", de: "Die Blätter vergilben und fallen im Hochsommer, zuerst die inneren und unteren." } },
    frost: { tissues: { "leaves-top": { share: 0.7, size: 0.85, material: "poplar-leaf-frost" }, "leaves-early": { share: 0.9, size: 0.92, material: "poplar-leaf-frost" }, "leaves-late": { share: 0.95, size: 0.95, material: "poplar-leaf-frost" } }, parts: [], notes: { en: "A late frost blackens the soft young leaves, most at the exposed top.", de: "Spätfrost schwärzt die weichen jungen Blätter, am stärksten am freien Wipfel." } },
  },
  swatches: swatches({
    "poplar-bark": "bark", "poplar-leaf": "leaf", "poplar-wood": "pale-wood", "poplar-twig": "yellow-twig", "poplar-catkin": "catkin-red", "poplar-catkin-bud": "fruit-brown", "poplar-catkin-spent": "fruit-brown",
    "poplar-leaf-young": "leaf-young", "poplar-leaf-fresh": "leaf", "poplar-leaf-lime": "leaf-young", "poplar-leaf-autumn": "leaf-yellow", "poplar-leaf-gold": "leaf-yellow", "poplar-leaf-turning": "leaf-young", "poplar-leaf-last": "leaf-brown", "poplar-leaf-dry": "leaf-yellow", "poplar-leaf-frost": "leaf-dark", "poplar-litter": "leaf-yellow", "poplar-snow": "snow",
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
