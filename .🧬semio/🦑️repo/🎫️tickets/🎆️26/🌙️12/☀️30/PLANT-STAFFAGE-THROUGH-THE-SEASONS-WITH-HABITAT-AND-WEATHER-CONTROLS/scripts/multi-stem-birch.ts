/** 🌳️ The seasons of the multi-stem silver birch (Betula pendula): `node multi-stem-birch.ts [out.json]` writes `🗂️catalog/🌳️vegetation/multi-stem-birch/🍂️season/🔣️.json`.
 *
 * Winter habit: three white stems, thin ascending branches that are already red-brown, and from them a veil of hair-fine purple-brown shoots that hang plumb; stiff male catkins in twos and threes at the shoot ends all winter, yellow tassels before the leaves, small pendulous fruit catkins in summer, clear yellow in autumn.
 *
 * @see ./kit/🟦️.ts — the kit
 * @see ./m04/tube.ts — true axes of the baked stems and branches
 * @see https://en.wikipedia.org/wiki/Betula_pendula — Wikipedia, Betula pendula
 * @see https://plants.ces.ncsu.edu/plants/betula-pendula/ — NC State Extension, Betula pendula
 */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, blob, catkins, census, cross, DOWN, ends, exposure, len, mul, rnd, smooth, sub, sway, unit, UP, type Site, type Vec, fruit, grow, leaves, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "./kit/🟦️.ts";
import { scatter, tissueOf, tufts } from "./f04/lib.ts";
import { swatches } from "./m04/swatch.ts";
import { reattached, withTubes } from "./m04/tube.ts";

const plant = withTubes(readPlant("multi-stem-birch"));
const each = <T>(make: (s: Scale) => T): Record<Scale, T> => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as unknown as Record<Scale, T>;
const limbs = (w: { readonly id: string }): boolean => !w.id.startsWith("strand-");

const habit: Habit = { seed: "birch", spacingM: 0.42, stepM: 0.16, killM: 0.34, inertia: 0.8, light: -0.1, hostRadiusM: 0.045, tipRadiusM: 0.005, maxLengthM: 1.6, reachM: 0.9, coneDeg: 80, turnDeg: 12, forkDeg: 50, slender: 60, lateralShare: 0.5, tip: "weeping", tipLift: 0.22, tipShare: 0.6, lofts: 240, minLengthM: 0.35, sections: 6 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.5, stepM: 0.2, killM: 0.36, tipRadiusM: 0.01, lofts: 150, minLengthM: 0.5 },
  200: { ...habit, spacingM: 0.7, stepM: 0.26, killM: 0.45, tipRadiusM: 0.02, reachM: 1.2, lofts: 70, minLengthM: 0.6, sections: 5 },
  500: { ...habit, spacingM: 1.0, stepM: 0.4, killM: 0.6, tipRadiusM: 0.05, reachM: 1.6, maxLengthM: 2.2, hostRadiusM: 0.12, lofts: 46, minLengthM: 0.7, sections: 4 },
};
const grown = each((s) => reattached(plant.levels[s].wood.filter(limbs), grow(plant, s, habits[s], { from: limbs })));
const forked: Record<Scale, Twig[]> = {
  50: ends(plant, 50, grown[50], { seed: "birch", phyllotaxis: "alternate", nodes: 3, everyM: 0.17, angleDeg: 40, lengthM: 0.52, radiusM: 0.005, lift: -0.9, keep: 0.62 }),
  100: ends(plant, 100, grown[100], { seed: "birch", phyllotaxis: "alternate", nodes: 2, everyM: 0.26, angleDeg: 40, lengthM: 0.6, radiusM: 0.01, lift: -0.9, keep: 0.55 }),
  200: ends(plant, 200, grown[200], { seed: "birch", phyllotaxis: "alternate", nodes: 1, everyM: 0.4, angleDeg: 40, lengthM: 0.7, radiusM: 0.02, lift: -0.9, keep: 0.5 }),
  500: [],
};
/** 🎋️ The hanging shoots of the tops: the thin top branches of the plant carry leaf sprays too slim for the grower to fill, so each gets its own shoots, leaving at half its length, beyond and at its end, arching out and ending plumb. */
const topShoots = (s: Scale): Twig[] => plant.levels[s].wood.filter((w) => /^(branch-t|tip-)/u.test(w.id)).flatMap((w) => (s === 50 ? [0.45, 0.7, 1] : s === 500 ? [1] : [0.6, 1]).map((share, k) => {
  const i = Math.min(w.path.length - 1, Math.round(share * (w.path.length - 1)));
  const key = `top/${w.id}/${k}`;
  const d = unit(sub(w.path[i]!, w.path[i - 1]!));
  const side = mul(unit(cross(d, UP)), k % 2 === 0 ? 1 : -1);
  const scale = (0.75 + 0.6 * rnd(`${key}/length`)) * (s === 50 ? 1 : s === 500 ? 2 : 1.25);
  const steps: Vec[] = [unit(add(d, mul(side, 0.7))), unit(add(mul(d, 0.25), side)), unit(add(mul(side, 0.7), mul(DOWN, 0.5))), unit(add(mul(side, 0.25), DOWN)), unit(add(mul(side, 0.05 * sway(`${key}/sway`)), DOWN))];
  const bent = steps.reduce<Vec[]>((points, step, n) => [...points, add(points.at(-1)!, mul(step, [0.12, 0.12, 0.13, 0.15, 0.2][n]! * scale))], [w.path[i]!]);
  const path = smooth(bent, bent.map(() => 0), s === 50 ? 8 : 6).path;
  const tip = habits[s].tipRadiusM;
  return { key, bone: w.bone, order: 2, path, radii: path.map((_, n) => Math.max(tip, Math.min(w.radii[i]!, tip * (1.5 - (0.5 * n) / (path.length - 1))))), lengthM: 0.72 * scale };
}));
const twigs = each((s) => [...grown[s], ...forked[s], ...topShoots(s)]);

const hair = { material: "birch-twig", tone: 0.3, prefix: "twig" };
const grey = { material: "birch-catkin", tone: 0.45 };
const green = { material: "birch-fruit", tone: 0.6 };
const sprout = { material: "birch-bud-green", tone: 0.62 };
const young = { material: "birch-leaf-young", tone: 0.68 };
const fallen = { material: "birch-litter", tone: 0.72 };
const white = { material: "birch-snow", tone: 0.96 };

const shootEnds = (s: Scale) => tips(plant, twigs[s]);
type Stretch = Site & { readonly lengthM: number };
/** 🧷️ The stretches of the shoots between two stations, where the drawn loft passes exactly: each carries a garland of leaves from its upper station down. */
const stretches = (s: Scale): Stretch[] => twigs[s].flatMap((t) => t.path.slice(1, -1).map((p, i) => {
  const d = sub(t.path[i + 2]!, p);
  return { key: `${t.key}/s${i}`, p, axis: unit(d), out: unit(d), r: t.radii[i + 1]!, bone: t.bone, order: t.order, exposure: exposure(plant, p), lengthM: len(d) };
}));
/** 🌿️ Leaf strands: the young leaves of one stretch of a hanging shoot as one slim body about it from station to station, so that both its ends lie on the shoot and it stays there at any size, `widthM` wide; `part` shortens it from its upper end (the opening bud is the first fifth); a veil of thousands of leaves of 2 to 6 cm is below what a drawing of the whole tree can show leaf by leaf. */
const strands = (s: Scale, count: number, widthM: number, dress: { readonly material: string; readonly tone: number; readonly prefix: string }, part = 1) =>
  (take(stretches(s), count, "chance", { least: 0.08, seed: "leaf" }) as Stretch[]).map((site, i) => {
    const wide = widthM * (0.8 + 0.4 * rnd(`${site.key}/strand`));
    const long = part < 1 ? Math.max(site.lengthM * part, wide * 1.4) : site.lengthM;
    return blob(plant, site.bone, add(site.p, mul(site.axis, long / 2)), site.axis, UP, [long / 2, wide / 2, wide * 0.36], dress, i + 1);
  });
const along = (s: Scale, everyM: number) => nodes(plant, twigs[s], { everyM, phyllotaxis: "alternate", angleDeg: 50, from: 0.35, to: 0.9 });

const parts = [
  part("twigs", { en: "Hair-fine hanging shoots", de: "Haarfeine, hängende Triebe" }, "base", 40, {
    50: twigSolids(plant, twigs[50], hair), 100: twigSolids(plant, twigs[100], hair), 200: twigSolids(plant, twigs[200], hair), 500: twigSolids(plant, twigs[500], hair),
  }, { en: "1:50: from every branch of the plant arching shoots that end hanging, each with up to three plumb side shoots of half a metre, and three shoots of their own on every thin top branch, all at the printable 10 mm (true 2 to 4 mm); 1:100: fewer shoots of 20 mm with one or two hanging side shoots; 1:200: the arching shoots at 40 mm with one side shoot; 1:500: 46 arching shoots of 10 cm and one hanging shoot at the end of every top branch, which keep the veil of the bare crown.", de: "1:50: von jedem Ast der Pflanze bogige Triebe, die hängend enden, jeder mit bis zu drei lotrechten Seitentrieben von einem halben Meter, dazu drei eigene Triebe an jedem dünnen Wipfelast, alle in den druckbaren 10 mm (wahr 2 bis 4 mm); 1:100: weniger Triebe von 20 mm mit ein bis zwei hängenden Seitentrieben; 1:200: die Bogentriebe mit 40 mm und einem Seitentrieb; 1:500: 46 Bogentriebe von 10 cm und ein hängender Trieb am Ende jedes Wipfelastes, die den Schleier der kahlen Krone halten." }, "branch-bark"),
  part("catkins", { en: "Male catkins in twos and threes at the shoot ends", de: "Männliche Kätzchen zu zweit und dritt an den Triebenden" }, "base", 1.5, {
    50: catkins(plant, 50, take(shootEnds(50), 260, "chance", { least: 0.15, seed: "catkin" }), { ...grey, prefix: "catkin", lengthM: 0.04, widthM: 0.0102, count: 3, hang: 0.8, fanDeg: 22 }),
    100: catkins(plant, 100, take(shootEnds(100), 70, "chance", { least: 0.3, seed: "catkin" }), { ...grey, prefix: "catkin", lengthM: 0.045, widthM: 0.0205, count: 1, hang: 0.85 }),
    200: catkins(plant, 200, take(shootEnds(200), 44, "chance", { least: 0.3, seed: "catkin" }), { ...grey, prefix: "catkin", lengthM: 0.075, widthM: 0.041, count: 1, hang: 0.9 }),
  }, { en: "Drawn as the closed winter catkin, the stages lengthen them to flowering size. 1:50: three catkins of 40 by 10 mm at 260 shoot ends (raised from the true 25 by 5 mm to the feature; in flower 7 cm by 18 mm); 1:100: every group one body of 45 by 21 mm; 1:200: 44 bodies of 7.5 by 4.1 cm; 1:500: below the printable feature.", de: "Als geschlossenes Winterkätzchen gezeichnet, die Stadien strecken sie zur Blühgröße. 1:50: drei Kätzchen von 40 auf 10 mm an 260 Triebenden (von wahren 25 auf 5 mm auf die druckbare Größe angehoben; blühend 7 cm auf 18 mm); 1:100: jede Gruppe ein Körper von 45 auf 21 mm; 1:200: 44 Körper von 7,5 auf 4,1 cm; 1:500: unter der druckbaren Größe." }),
  part("fruit-catkins", { en: "Pendulous fruit catkins", de: "Hängende Fruchtkätzchen" }, "base", 1.2, {
    50: fruit(plant, 50, take(along(50, 0.22), 110, "exposure"), { ...green, prefix: "fruit", form: "mass", sizeM: 0.034, widthM: 0.012, stalkM: 0.004, hang: 0.9 }),
    100: fruit(plant, 100, take(along(100, 0.3), 56, "chance", { least: 0.25, seed: "fruit" }), { ...green, prefix: "fruit", form: "mass", sizeM: 0.045, widthM: 0.021, stalkM: 0, hang: 0.9 }),
  }, { en: "1:50: single cylindrical catkins of 34 by 12 mm hanging from short side spurs, at the 110 most exposed places; 1:100: 56 bodies drawn 45 by 21 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: einzelne walzenförmige Kätzchen von 34 auf 12 mm, die an kurzen Seitensprossen hängen, an den 110 freiesten Stellen; 1:100: 56 Körper, 45 auf 21 mm gezeichnet; 1:200 und 1:500: unter der druckbaren Größe." }),
  part("bud-tips", { en: "Green tips of the opening buds along the hanging shoots", de: "Grüne Spitzen der aufbrechenden Knospen an den hängenden Trieben" }, "base", 1, {
    50: strands(50, 600, 0.026, { ...sprout, prefix: "tip" }, 0.22),
    100: strands(100, 330, 0.034, { ...sprout, prefix: "tip" }, 0.25),
    200: strands(200, 150, 0.06, { ...sprout, prefix: "tip" }, 0.3),
    500: tufts(plant, 500, shootEnds(500), { ...sprout, prefix: "tip", lengthM: 0.24, widthM: 0.13, hang: 1 }),
  }, { en: "The first green of the year at the places of the later leaf strands, drawn at its own size so that nothing has to be shrunk: 1:50: 600 bodies of 26 mm, a fifth of a stretch long; 1:100: 330 of 34 mm; 1:200: 150 of 6 cm; 1:500: one of 24 by 13 cm a shoot end.", de: "Das erste Grün des Jahres an den Stellen der späteren Laubstränge, in eigener Größe gezeichnet, damit nichts verkleinert werden muss: 1:50: 600 Körper von 26 mm, ein Fünftel eines Abschnitts lang; 1:100: 330 von 34 mm; 1:200: 150 von 6 cm; 1:500: einer von 24 auf 13 cm je Triebende." }, "leaf-crown"),
  part("leaf-tufts", { en: "Strands of young leaves along the hanging shoots", de: "Stränge jungen Laubs an den hängenden Trieben" }, "base", 8, {
    50: strands(50, 600, 0.11, { ...young, prefix: "tuft" }),
    100: strands(100, 330, 0.14, { ...young, prefix: "tuft" }),
    200: strands(200, 150, 0.2, { ...young, prefix: "tuft" }),
    500: tufts(plant, 500, shootEnds(500), { ...young, prefix: "tuft", lengthM: 0.75, widthM: 0.42, hang: 1 }),
  }, { en: "1:50: the leaves of 600 stretches of the hanging shoots as slim bodies about the shoot, 11 cm wide when full grown and as long as the stretch (the single leaf of 2 to 6 cm is 0.4 to 1.2 mm on paper and would not read); the stages grow them from a green tip to the full strand; 1:100: 330 strands of 14 cm; 1:200: 150 strands of 20 cm; 1:500: one hanging body of 75 by 42 cm at every shoot end, so that leafing out shows at this scale too.", de: "1:50: das Laub von 600 Abschnitten der hängenden Triebe als schlanke Körper um den Trieb, ausgewachsen 11 cm breit und so lang wie der Abschnitt (das einzelne Blatt von 2 bis 6 cm misst auf dem Papier 0,4 bis 1,2 mm und wäre nicht lesbar); die Stadien lassen sie von der grünen Spitze zum vollen Strang wachsen; 1:100: 330 Stränge von 14 cm; 1:200: 150 Stränge von 20 cm; 1:500: ein hängender Körper von 75 auf 42 cm an jedem Triebende, damit der Austrieb auch in diesem Maßstab sichtbar ist." }, "leaf-crown"),
  part("litter", { en: "Fallen leaves around the stool", de: "Falllaub um den Stock" }, "centre", 9, {
    50: scatter(plant, 50, { ...fallen, prefix: "litter", radiusM: 5.2, handfuls: 170, leafM: 0.055, widthM: 0.045 }),
    100: scatter(plant, 100, { ...fallen, prefix: "litter", radiusM: 5.2, handfuls: 90, leafM: 0.09, widthM: 0.075 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 4.6, rings: 7, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 4.8, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 170 loose handfuls of two to five small leaves of 55 mm; 1:100: 90 handfuls, drawn 9 cm; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 170 lose Handvoll zu je zwei bis fünf Stück kleiner Blätter von 55 mm; 1:100: 90 Handvoll, 9 cm gezeichnet; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on branches and arching shoots", de: "Schnee auf Ästen und Bogentrieben" }, "centre", 60, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood.filter((w) => /^(br-|tip-|branch-)/u.test(w.id)), ...grown[50].slice(0, 60)], depthM: 0.035, minRadiusM: 0.006 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood.filter((w) => /^(br-|tip-|branch-)/u.test(w.id)), ...grown[100].slice(0, 20)], depthM: 0.04, minRadiusM: 0.01 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: plant.levels[200].wood.filter((w) => /^(br-|tip-|branch-)/u.test(w.id)), depthM: 0.06, minRadiusM: 0.012 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: plant.levels[500].wood.filter((w) => /^(br-|tip-)/u.test(w.id)), depthM: 0.1, minRadiusM: 0.012 }),
  }, { en: "1:50: a thin ridge on every stretch of branch and stronger shoot that rises less than 50 degrees; the hanging shoots hold none; 1:100: on branches and the strongest shoots; 1:200 and 1:500: on the branches.", de: "1:50: ein dünner Grat auf jedem Abschnitt von Ast und kräftigerem Trieb, der flacher als 50 Grad steigt; die hängenden Triebe halten keinen; 1:100: auf Ästen und den kräftigsten Trieben; 1:200 und 1:500: auf den Ästen." }),
];

const brown = look(1, 1, "birch-twig");
const rest = { strands: look(0), "thin-branches": brown };
/** 🍃️ The six leaf tissues: a spray is a spine along its branch, hangers on the spine and ends on the hangers; a hanger must not leave before its ends, nor a spine before its hangers, or what hangs on them hangs in the air. The tops and every second branch (`early`) turn and fall ahead of the six arms and the branches between (`late`). */
const PACES = ["early", "late"] as const;
const LEVELS = ["spines", "hangers", "ends"] as const;
const paceOf = (id: string): (typeof PACES)[number] => (/^leaf-(t|fol-|stem-)/u.test(id) || /^leaf-[lcr][13579]/u.test(id) ? "early" : "late");
const levelOf = (id: string): (typeof LEVELS)[number] => (/-s$/u.test(id) ? "spines" : /-v\d+-\d+$/u.test(id) ? "ends" : "hangers");
type Sprays<T> = { readonly spines: T; readonly hangers: T; readonly ends: T };
const crown = <T>(early: Sprays<T> | T, late: Sprays<T> | T = early): Record<string, T> => Object.fromEntries(PACES.flatMap((pace) => LEVELS.map((level) => {
  const of = pace === "early" ? early : late;
  return [`leaves-${pace}-${level}`, typeof of === "object" && of !== null && "spines" in of ? (of as Sprays<T>)[level] : (of as T)];
})));
const sprays = (spines: readonly number[] | number, hangers: readonly number[] | number, ends: readonly number[] | number, material: readonly string[] | string): Sprays<ReturnType<typeof look>> => ({ spines: look(spines, 1, material), hangers: look(hangers, 1, material), ends: look(ends, 1, material) });
const season: Season = {
  asset: "multi-stem-birch",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Shoots grown with the season kit from the true axes of the baked branches into the leaf sprays, organs placed and sized after descriptions of Betula pendula (sources in the ticket report).", de: "Triebe mit dem Jahreszeiten-Baukasten aus den wahren Achsen der Äste in die Laubwedel gewachsen, Organe nach Beschreibungen von Betula pendula gesetzt und bemessen (Quellen im Ticketbericht)." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A multi-stem silver birch (Betula pendula) of about 12 m: three slender, slightly splayed white stems grow from one stool, with ascending branches that end in light, airy crowns of pendulous twigs; dark lenticels mark the white bark and the stem bases are dark and fissured.", de: "Eine mehrstämmige Sandbirke (Betula pendula) von etwa 12 m: drei schlanke, leicht gespreizte weiße Stämme wachsen aus einem Stock, mit aufsteigenden Ästen, die in leichten, luftigen Kronen aus hängenden Zweigen enden; dunkle Lentizellen zeichnen die weiße Rinde, die Stammbasen sind dunkel und rissig." },
  materials: [
    tint("birch-twig", { en: "Purple-brown, glossy bark of shoots and thin branches", de: "Purpurbraune, glänzende Rinde von Trieben und dünnen Ästen" }, "#5b424a", { emissivity: 0.95 }),
    tint("birch-twig-spring", { en: "Shoots with swelling buds, violet-brown haze", de: "Triebe mit schwellenden Knospen, violettbrauner Schleier" }, "#6a4a58", { emissivity: 0.95 }),
    tint("birch-catkin", { en: "Closed grey-brown male catkins", de: "Geschlossene, graubraune männliche Kätzchen" }, "#7a6a58"),
    tint("birch-catkin-swell", { en: "Lengthening catkins, yellow-brown", de: "Sich streckende Kätzchen, gelbbraun" }, "#9c8a52"),
    tint("birch-bud-green", { en: "Green tips of the opening buds", de: "Grüne Spitzen der aufbrechenden Knospen" }, "#8fa858"),
    tint("birch-leaf-flag", { en: "Late-summer leaves with the first yellowish green", de: "Spätsommerblätter mit dem ersten Gelbgrün" }, "#809444"),
    tint("birch-leaf-lime", { en: "Leaves turning, light yellowish green", de: "Umfärbende Blätter, helles Gelbgrün" }, "#b2c04a"),
    tint("birch-leaf-yellow", { en: "Clear light yellow autumn leaves", de: "Klar hellgelbe Herbstblätter" }, "#e4cb42"),
    tint("birch-leaf-gold", { en: "Deep golden autumn leaves", de: "Tief goldgelbe Herbstblätter" }, "#dcae36"),
    tint("birch-leaf-lingering", { en: "Leaves still green while the rest is gold", de: "Noch grüne Blätter, während der Rest golden ist" }, "#9aa648"),
    tint("birch-catkin-green", { en: "Short green catkins for next year", de: "Kurze, grüne Kätzchen fürs nächste Jahr" }, "#84935a"),
    tint("birch-catkin-flower", { en: "Flowering catkins, yellow with pollen", de: "Blühende Kätzchen, gelb vom Pollen" }, "#c8b864"),
    tint("birch-catkin-spent", { en: "Spent brown catkins", de: "Verblühte, braune Kätzchen" }, "#8a7350"),
    tint("birch-fruit", { en: "Green fruit catkins", de: "Grüne Fruchtkätzchen" }, "#7d9a55"),
    tint("birch-fruit-ripe", { en: "Brown, crumbling fruit catkins", de: "Braune, zerfallende Fruchtkätzchen" }, "#8b6c45"),
    tint("birch-leaf-young", { en: "Light, bright green young leaves", de: "Helle, leuchtend grüne junge Blätter" }, "#a2c25a"),
    tint("birch-leaf-fresh", { en: "Fresh green leaves", de: "Frischgrüne Blätter" }, "#7fa84c"),
    tint("birch-leaf-late", { en: "Dull dark late-summer leaves", de: "Stumpfe, dunkle Spätsommerblätter" }, "#5c7c40"),
    tint("birch-leaf-autumn", { en: "Clear golden-yellow autumn leaves", de: "Klar goldgelbe Herbstblätter" }, "#d7b843"),
    tint("birch-leaf-last", { en: "Last yellow-brown leaves", de: "Letzte, gelbbraune Blätter" }, "#b9954a"),
    tint("birch-leaf-dry", { en: "Leaves yellowing early in drought", de: "Bei Trockenheit früh vergilbende Blätter" }, "#b5ad55"),
    tint("birch-litter", { en: "Yellow leaf litter", de: "Gelbes Falllaub" }, "#c8a94a"),
    tint("birch-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "birch-bark": "#e6e3da", "birch-bark-base": "#3f3b37", "birch-leaf": "#6b9447", "birch-wood": "#dfd0ab" },
  tissues: [
    ...PACES.flatMap((pace) => LEVELS.map((level) => tissueOf(plant, `leaves-${pace}-${level}`, { en: `Leaf sprays, ${pace === "early" ? "turning first" : "turning last"}: ${level === "spines" ? "spines along the branches" : level === "hangers" ? "hanging pieces" : "hanging ends"}`, de: `Laubwedel, ${pace === "early" ? "zuerst" : "zuletzt"} färbend: ${level === "spines" ? "Rücken entlang der Äste" : level === "hangers" ? "hängende Stücke" : "hängende Enden"}` }, ["birch-leaf"], (id) => paceOf(id) === pace && levelOf(id) === level))),
    { id: "strands", title: { en: "Hanging strands inside the leaf sprays, replaced by the grown shoots", de: "Hängende Fäden in den Laubwedeln, durch die gewachsenen Triebe ersetzt" }, materials: ["birch-bark"], ids: ["strand-"], pivot: "base" },
    { id: "thin-branches", title: { en: "Thin branches and leaders, not yet white", de: "Dünne Äste und Wipfeltriebe, noch nicht weiß" }, materials: ["birch-bark"], ids: ["branch-", "tip-", "leader-"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", { ...crown(look(0)), ...rest }, { twigs: look(1), catkins: look(1, 1, "birch-catkin"), litter: look([1, 0.3]) }, { en: "White stems under a veil of hanging purple-brown shoots; stiff grey-brown catkins at the ends.", de: "Weiße Stämme unter einem Schleier hängender, purpurbrauner Triebe; steife graubraune Kätzchen an den Enden." }),
    stage(plant, "bud-swell", { ...crown(look(0)), strands: look(0), "thin-branches": look(1, 1, ["birch-twig", "birch-twig-spring"]) }, { twigs: look(1, 1, ["birch-twig", "birch-twig-spring"]), catkins: look(1, [1, 1.25], ["birch-catkin", "birch-catkin-swell"]), "bud-tips": look([0, 0.5], 1, "birch-bud-green"), litter: look([0.3, 0]) }, { en: "The crown takes on a violet-brown haze with green bud tips, the catkins lengthen.", de: "Die Krone bekommt einen violettbraunen Schleier mit grünen Knospenspitzen, die Kätzchen strecken sich." }),
    stage(plant, "flowering", { ...crown(look(0)), strands: look(0), "thin-branches": look(1, 1, ["birch-twig-spring", "birch-twig"]) }, { twigs: look(1, 1, ["birch-twig-spring", "birch-twig"]), catkins: look(1, [1.25, 1.8, 1.8], ["birch-catkin-swell", "birch-catkin-flower"]), "bud-tips": look([0.5, 0.8], [1, 1.7], ["birch-bud-green", "birch-leaf-young"]) }, { en: "Yellow tassels hang from the shoot ends while the first leaves are only a green tinge.", de: "Gelbe Quasten hängen an den Triebenden, die ersten Blätter sind erst ein grüner Hauch." }),
    stage(plant, "leaf-out", { ...crown(sprays([0, 0, 0, 0, 0, 0.9, 1, 1, 1], [0, 0, 0, 0, 0, 0, 1, 1, 1], [0, 0, 0, 0, 0, 0, 0, 1, 1], ["birch-leaf-young", "birch-leaf-fresh"]), sprays([0, 0, 0, 0, 0, 0.6, 1, 1, 1], [0, 0, 0, 0, 0, 0, 0.5, 1, 1], [0, 0, 0, 0, 0, 0, 0, 0.5, 1], ["birch-leaf-young", "birch-leaf-fresh"])), ...rest }, { twigs: look(1), catkins: look([1, 0.4, 0], 1.8, ["birch-catkin-flower", "birch-catkin-spent"]), "bud-tips": look([0.8, 0, 0], 1.7, "birch-leaf-young"), "leaf-tufts": look([0, 1, 1, 1, 1, 1, 1, 0.9, 0.75], [0.42, 0.65, 0.85, 1, 1], ["birch-leaf-young", "birch-leaf-fresh"]) }, { en: "A light green veil of small triangular leaves that closes into sprays at the end; the spent catkins drop.", de: "Ein hellgrüner Schleier kleiner, dreieckiger Blätter, der sich am Ende zu Wedeln schließt; die verblühten Kätzchen fallen." }),
    stage(plant, "full-leaf", { ...crown(look(1, 1, ["birch-leaf-fresh", "birch-leaf"])), ...rest }, { twigs: look(1), "leaf-tufts": look([0.75, 0.45], 1, ["birch-leaf-fresh", "birch-leaf"]), "fruit-catkins": look([0, 1], [0.5, 1], "birch-fruit") }, { en: "Airy mid-green crown; small green fruit catkins hang among the leaves.", de: "Luftige, mittelgrüne Krone; kleine grüne Fruchtkätzchen hängen zwischen den Blättern." }),
    stage(plant, "fruit-ripe", { ...crown(look(1, 1, ["birch-leaf", "birch-leaf-flag"]), look(1, 1, ["birch-leaf", "birch-leaf-late"])), ...rest }, { twigs: look(1), "leaf-tufts": look(0.45, 1, ["birch-leaf", "birch-leaf-late"]), "fruit-catkins": look([1, 0.5], 1, ["birch-fruit", "birch-fruit-ripe"]) }, { en: "Fruit catkins turn brown and crumble; the leaves dull, the tops and single branches show the first yellowish green.", de: "Die Fruchtkätzchen werden braun und zerfallen; das Laub wird stumpf, die Wipfel und einzelne Äste zeigen das erste Gelbgrün." }),
    stage(plant, "autumn-colour", { ...crown(sprays(1, 1, [1, 0.5], ["birch-leaf-flag", "birch-leaf-lime", "birch-leaf-yellow", "birch-leaf-gold"]), sprays(1, 1, [1, 0.9], ["birch-leaf-late", "birch-leaf-late", "birch-leaf-flag", "birch-leaf-lingering"])), ...rest }, { twigs: look(1), "leaf-tufts": look(0.45, 1, ["birch-leaf-late", "birch-leaf-flag", "birch-leaf-lime", "birch-leaf-yellow", "birch-leaf-autumn"]), "fruit-catkins": look([0.5, 0.1], 1, "birch-fruit-ripe"), catkins: look([0, 1], 1, "birch-catkin-green"), litter: look([0, 0.35]) }, { en: "Clear golden yellow, the tops and every other branch ahead of the rest; next year's short green catkins already sit at the shoot ends.", de: "Klares Goldgelb, die Wipfel und jeder zweite Ast dem Rest voraus; die kurzen grünen Kätzchen fürs nächste Jahr sitzen schon an den Triebenden." }),
    stage(plant, "leaf-fall", { ...crown(sprays([1, 1, 1, 0.8, 0.4, 0.1, 0], [1, 1, 0.5, 0.1, 0, 0, 0], [0.5, 0, 0, 0, 0, 0, 0], ["birch-leaf-gold", "birch-leaf-last"]), sprays([1, 1, 1, 1, 1, 0.5, 0], [1, 1, 1, 0.6, 0.1, 0, 0], [0.9, 0.5, 0, 0, 0, 0, 0], ["birch-leaf-lingering", "birch-leaf-lime", "birch-leaf-yellow", "birch-leaf-autumn"])), ...rest }, { twigs: look(1), "leaf-tufts": look([0.45, 0.45, 0.25, 0], [1, 0.8], ["birch-leaf-autumn", "birch-leaf-last"]), "fruit-catkins": look([0.1, 0], 1, "birch-fruit-ripe"), catkins: look(1, 1, ["birch-catkin-green", "birch-catkin"]), litter: look([0.35, 1]) }, { en: "The crown thins fast, every spray from its hanging ends up to its spine, down to a few single yellow-brown leaves; yellow litter lies around the stool.", de: "Die Krone lichtet sich rasch, jeder Wedel von den hängenden Enden zum Rücken hin, bis auf einzelne gelbbraune Blätter; gelbes Falllaub liegt um den Stock." }),
  ],
  weather: {
    snow: { tissues: crown({ share: 1, size: 1, material: "birch-snow" }), parts: ["snow"], notes: { en: "Thin snow ridges on the branches; leaves, where there are any, whiten.", de: "Dünne Schneegrate auf den Ästen; Laub, wo vorhanden, wird weiß." } },
    drought: { tissues: crown({ spines: { share: 1, size: 1, material: "birch-leaf-dry" }, hangers: { share: 1, size: 1, material: "birch-leaf-dry" }, ends: { share: 0.15, size: 1, material: "birch-leaf-dry" } }, { spines: { share: 1, size: 1, material: "birch-leaf-dry" }, hangers: { share: 1, size: 1, material: "birch-leaf-dry" }, ends: { share: 0.6, size: 1, material: "birch-leaf-dry" } }), parts: [], notes: { en: "The shallow-rooted birch yellows and sheds leaves early, the hanging ends first.", de: "Die flach wurzelnde Birke vergilbt und wirft früh Laub ab, die hängenden Enden zuerst." } },
  },
  swatches: swatches({
    "birch-bark": "white-bark", "birch-bark-base": "bark", "birch-leaf": "leaf", "birch-wood": "pale-wood", "birch-twig": "twig", "birch-twig-spring": "catkin-purple",
    "birch-catkin": "fruit-brown", "birch-catkin-swell": "fruit-brown", "birch-bud-green": "leaf-young", "birch-leaf-gold": "leaf-yellow", "birch-leaf-lime": "leaf-young", "birch-leaf-yellow": "leaf-yellow", "birch-leaf-flag": "leaf", "birch-leaf-lingering": "leaf", "birch-catkin-green": "fruit-green", "birch-catkin-flower": "catkin-yellow", "birch-catkin-spent": "fruit-brown", "birch-fruit": "fruit-green", "birch-fruit-ripe": "fruit-brown",
    "birch-leaf-young": "leaf-young", "birch-leaf-fresh": "leaf", "birch-leaf-late": "leaf-shade", "birch-leaf-autumn": "leaf-yellow", "birch-leaf-last": "leaf-brown", "birch-leaf-dry": "leaf-yellow", "birch-litter": "leaf-yellow", "birch-snow": "snow",
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
