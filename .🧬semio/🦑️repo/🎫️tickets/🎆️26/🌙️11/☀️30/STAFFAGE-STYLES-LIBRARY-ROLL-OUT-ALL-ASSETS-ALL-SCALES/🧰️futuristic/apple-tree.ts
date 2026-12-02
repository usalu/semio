/** 🌳️ The apple tree, futuristic, at 1:100, 1:200 and 1:500: the trunk pylon and hologram crystal crown of the approval set, generalised by hand per scale (panel, module, glyph).
 * A crown is a hand-written table of crystals (bone, swatch, extent ahead, up and left); the drawing shows every crystal in its three views and the model builds it in three tiers, so drawing and body are one figure.
 * @see ../🎚️futuristic-scale-rules.md
 */
import { Drawing, Model, both, box, octagon } from "./🧰️board.ts";
import type { P, Scale, V } from "./🧰️board.ts";

const FOLDER = "🌳️vegetation/apple-tree";
const MATERIALS = { "hull-deep": "apple-wood", hull: "apple-bark", "hull-lift": "apple-bark-young", visor: "apple-leaf-shade", holo: "apple-leaf-sun", cyan: "apple-twig", magenta: "apple-fruit", glow: "apple-twig" };
type View = "elevation" | "front" | "plan";
type Span = readonly [number, number];
type Crystal = readonly [bone: string, name: string, swatch: "visor" | "holo", ahead: Span, up: Span, left: Span, chamfer: number];
type Fruit = readonly [bone: string, x: number, y: number, z: number, views: string];
type Loose = readonly [bone: string, x: number, y: number, z: number, r: number];
const VIEWS: readonly View[] = ["elevation", "front", "plan"];
const TIER = 0.38, TAPER = 0.72;

/** 📏️ A straight tapered strut from `a` to `b` with the half widths `wa` and `wb`. */
function strut(a: V, b: V, wa: number, wb: number): V[] {
  const length = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const nx = -(b[1] - a[1]) / length, ny = (b[0] - a[0]) / length;
  const r = (n: number) => Math.round(n * 10000) / 10000;
  return [[r(a[0] + nx * wa), r(a[1] + ny * wa)], [r(a[0] - nx * wa), r(a[1] - ny * wa)], [r(b[0] - nx * wb), r(b[1] - ny * wb)], [r(b[0] + nx * wb), r(b[1] + ny * wb)]];
}
const diamond = (x: number, y: number, r: number): V[] => [[x - r, y], [x, y - r], [x + r, y], [x, y + r]];
const loop = (points: readonly V[]): V[] => [...points, points[0]!];
/** 💎️ The outline of a three-tier crystal seen from the side: `inset` is what keel and crown lose on each side over the tier height. */
const facet = ([h0, h1]: Span, [y0, y1]: Span, tier: number): V[] => {
  const i = ((h1 - h0) * (1 - TAPER)) / 2;
  return [[h0 + i, y0], [h1 - i, y0], [h1, y0 + tier], [h1, y1 - tier], [h1 - i, y1], [h0 + i, y1], [h0, y1 - tier], [h0, y0 + tier]];
};

/** 🖼️ The crystals in the order they are painted in one view, the fruit seen from that view and the loose shards. */
function crown2d(d: Drawing, view: View, crystals: readonly Crystal[], order: readonly string[], fruit: readonly Fruit[], loose: readonly Loose[], look: { readonly facets: boolean; readonly hatch: boolean; readonly fruitR: number; readonly tier: number; readonly body: boolean }): void {
  d.on(view);
  order.forEach((name, rank) => {
    const [bone, , swatch, ahead, up, left, c] = crystals.find((crystal) => crystal[1] === name)!;
    const outline = view === "plan" ? box(ahead[0], left[0], ahead[1], left[1], c) : facet(view === "elevation" ? ahead : left, up, look.tier);
    const z = 2 + rank * 0.05;
    if (swatch === "visor" || look.body) d.plate(bone, `shard-${name}`, swatch, z, outline);
    else d.pane(bone, `shard-${name}`, swatch, z, outline, look.hatch ? "scanline" : null);
    if (swatch === "holo" && look.facets) {
      const m = 0.27;
      const inner = view === "plan" ? box(ahead[0] + m, left[0] + m, ahead[1] - m, left[1] - m, c * 0.6) : facet(view === "elevation" ? [ahead[0] + m, ahead[1] - m] : [left[0] + m, left[1] - m], [up[0] + m, up[1] - m], look.tier * 0.6);
      d.seam(bone, `shard-${name}-facet`, "cyan", z + 0.02, loop(inner));
    }
  });
  const at = (x: number, y: number, z: number): V => (view === "elevation" ? [x, y] : view === "front" ? [z, y] : [x, z]);
  loose.forEach(([bone, x, y, z, r], i) => (look.body ? d.plate(bone, `loose-${i}`, "holo", 6, octagon(...at(x, y, z), r)) : d.pane(bone, `loose-${i}`, "holo", 6, octagon(...at(x, y, z), r), null)));
  fruit.forEach(([bone, x, y, z, views], i) => {
    if (!views.includes(view[0]!)) return;
    if (look.body) d.plate(bone, `fruit-${i}`, "magenta", 7, diamond(...at(x, y, z), look.fruitR));
    else d.strip(bone, `fruit-${i}`, "magenta", 7, diamond(...at(x, y, z), look.fruitR));
  });
}

/** 🧊️ The crystals as keel, body and crown tier, a cyan belt round every hologram crystal, the fruit gems and the loose shards. */
function crown3d(m: Model, crystals: readonly Crystal[], fruit: readonly Fruit[], loose: readonly Loose[], look: { readonly belts: boolean; readonly fruitR: number; readonly tier: number }): void {
  const body = { role: "body" as const };
  for (const [bone, name, swatch, [x0, x1], [y0, y1], [z0, z1], c] of crystals) {
    const outline = box(x0, z0, x1, z1, c);
    m.plan(bone, `shard-${name}-keel`, swatch, outline, y0, y0 + look.tier, { ...body, taper: [TAPER, 1] })
      .plan(bone, `shard-${name}`, swatch, outline, y0 + look.tier, y1 - look.tier, body)
      .plan(bone, `shard-${name}-crown`, swatch, outline, y1 - look.tier, y1, { ...body, taper: [1, TAPER] });
    if (swatch === "holo" && look.belts) m.plan(bone, `shard-${name}-belt`, "cyan", box(x0 - 0.015, z0 - 0.015, x1 + 0.015, z1 + 0.015, c), (y0 + y1) / 2 - 0.03, (y0 + y1) / 2 + 0.03);
  }
  fruit.forEach(([bone, x, y, z], i) => m.turned(bone, `fruit-${i}`, "magenta", [x, y, z], [0, 1, 0], [[-look.fruitR * 1.15, 0], [0, look.fruitR], [look.fruitR * 1.15, 0]], body));
  loose.forEach(([bone, x, y, z, r], i) => m.plan(bone, `loose-${i}`, "holo", octagon(x, z, r), y - r, y + r, body));
}

const BRANCHES: readonly (readonly [string, P, P, number, number])[] = [
  ["sc-w1a", [0, 1.55, 0], [-1.379, 2.707, -0.218], 0.085, 0.06],
  ["sc-e1a", [0, 1.6, 0], [1.497, 2.77, 0.237], 0.085, 0.06],
  ["sc-w2a", [-0.004, 2.1, 0], [-1.037, 4.0425, 0.778], 0.07, 0.05],
  ["sc-e2a", [-0.006, 2.3, 0], [1.002, 4.367, -0.76], 0.07, 0.05],
  ["sc-w1b", [-1.379, 2.707, -0.218], [-2.944, 3.04, -0.218], 0.06, 0.035],
  ["sc-e1b", [1.497, 2.77, 0.237], [3.062, 3.103, 0.237], 0.06, 0.035],
  ["sc-w2b", [-1.037, 4.0425, 0.778], [-2.098, 5.103, 0.778], 0.05, 0.03],
  ["sc-e2b", [1.002, 4.367, -0.76], [2.006, 5.482, -0.76], 0.05, 0.03],
];

function panel(): void {
  const crystals: readonly Crystal[] = [
    ["fol-core-low", "core-low", "visor", [-1.9, 1.95], [2.66, 4.1], [-2.3, 1.8], 0.6],
    ["fol-core-up", "core-up", "visor", [-1.5, 1.7], [3.9, 5.3], [-1.6, 2.05], 0.5],
    ["fol-w1", "w1", "holo", [-3.429, -0.5], [2.3, 4.3], [-3.083, 2.9], 0.7],
    ["fol-e1", "e1", "holo", [0.6, 3.39], [2.3, 3.9], [-2.89, 3.083], 0.7],
    ["fol-e1", "e1-high", "visor", [1.2, 3.1], [2.9, 4.42], [-1.2, 1.4], 0.5],
    ["fol-w2", "w2", "holo", [-2.2, -0.15], [4.5, 5.97], [-0.55, 2.95], 0.5],
    ["fol-w2", "w2-back", "visor", [-2.8, -1], [3.9, 5.5], [-0.55, 2.2], 0.5],
    ["fol-e2", "e2", "holo", [0.4, 2.738], [3.85, 6.17], [-2.97, 0.3], 0.55],
    ["fol-top", "top", "holo", [-1.7, 1.8], [4.95, 6.396], [-2.09, 2.05], 0.6],
  ];
  const fruit: readonly Fruit[] = [
    ["fol-w1", -3.429, 3.3, 0.3, "ep"], ["fol-w1", -1.7, 3.2, -3.083, "efp"], ["fol-e1", 3.39, 3.3, -0.3, "efp"], ["fol-e1", 1.6, 3.3, 3.083, "fp"],
    ["fol-e2", 1.6, 5, -2.97, "efp"], ["fol-top", 1.8, 5.7, 0.6, "efp"], ["fol-w2", -1.2, 5.3, 2.95, "fp"],
  ];
  const loose: readonly Loose[] = [["fol-w1", -3.3, 4.45, 0.9, 0.12], ["fol-e1", 3.25, 4.1, -0.8, 0.12], ["fol-w2", -2.6, 5.75, 2.3, 0.1], ["fol-e2", 2.9, 5.9, -2.4, 0.11], ["fol-top", -1.9, 6.2, -1.9, 0.1], ["fol-top", 1.98, 6.25, 1.9, 0.09]];
  const d = new Drawing(FOLDER, 100);
  for (const view of ["elevation", "front"] as const) {
    d.on(view)
      .plate("root-plate", "pad", "hull-deep", 1, both([[0.62, 0], [0.62, 0.08], [0.54, 0.16]]))
      .strip("root-plate", "pad-light", "cyan", 1.2, box(-0.5, 0.045, 0.5, 0.095))
      .plate("root-plate", "flare", "hull", 1.1, both([[0.45, 0.16], [0.21, 0.4]]))
      .plate("trunk", "trunk-core", "hull-deep", 1.4, box(-0.07, 0.4, 0.07, 1.62))
      .plate("trunk", "trunk-0", "hull", 1.5, both([[0.21, 0.43], [0.195, 0.96]]))
      .plate("trunk", "trunk-1", "hull", 1.5, both([[0.195, 1.02], [0.17, 1.6]]))
      .strip("trunk", "trunk-light", "cyan", 1.7, box(-0.022, 0.52, 0.022, 1.48))
      .plate("ld", "leader", "hull", 1.3, [[-0.15, 1.64], [0.15, 1.64], [0.07, 3.8], [-0.11, 3.8]])
      .plate("ld-b", "leader-top", "hull", 1.3, [[-0.1, 3.8], [0.06, 3.8], [-0.01, 5.3], [-0.08, 5.3]]);
    for (const [bone, a, b, r0, r1] of view === "elevation" ? BRANCHES : BRANCHES.slice(0, 4)) d.plate(bone, `branch-${bone.slice(3)}`, "hull", 1.33, strut(view === "elevation" ? [a[0], a[1]] : [a[2], a[1]], view === "elevation" ? [b[0], b[1]] : [b[2], b[1]], r0, r1));
    d.strip("trunk", "fork-node", "cyan", 1.8, octagon(0, 1.6, 0.075));
  }
  const look = { facets: true, hatch: true, fruitR: 0.085, tier: TIER, body: false };
  crown2d(d, "elevation", crystals, ["core-low", "w2-back", "e1-high", "core-up", "e1", "w1", "w2", "e2", "top"], fruit, loose, look);
  crown2d(d, "front", crystals, ["w1", "w2-back", "w2", "core-low", "core-up", "e1-high", "top", "e2", "e1"], fruit, loose, look);
  crown2d(d, "plan", crystals, ["core-low", "w1", "e1", "e1-high", "w2-back", "core-up", "w2", "e2", "top"], fruit, loose, look);
  d.plate("root-plate", "pad", "hull-deep", 0.5, octagon(0, 0, 0.62))
    .plate("trunk", "trunk-1", "hull", 0.6, octagon(0, 0, 0.2))
    .ring("ld-b", "core-ring", "cyan", 6.5, [-0.045, 0], 0.26, 0.19, "detail")
    .strip("ld-b", "core-node", "glow", 6.6, octagon(-0.045, 0, 0.08));
  d.write({
    essence: { en: "The crystal tree at panel level: a trunk pylon in two plates on a dark core with one cyan light line, a lit fork, eight straight branch struts, and a crown of nine chamfered crystals in two depths (dark teal inside, scan-lined hologram teal with a cyan facet seam outside), seven magenta fruit gems on their faces and six loose shards hovering at the rim.", de: "Der Kristallbaum auf Paneelebene: ein Stammpylon aus zwei Platten auf dunklem Kern mit einer cyanfarbenen Lichtlinie, eine leuchtende Gabel, acht gerade Aststreben und eine Krone aus neun gefasten Kristallen in zwei Tiefen (innen dunkles Petrol, außen Hologramm-Petrol mit Scanlinien und cyanfarbener Facettenfuge), sieben magentafarbene Fruchtjuwelen auf ihren Flächen und sechs lose Scherben, die am Rand schweben." },
    proportions: { en: "6.40 m tall, crown 6.82 m along and 6.17 m across, trunk 0.42 m at the foot: the measured tree; every foliage bone keeps the extent of its lobe.", de: "6,40 m hoch, Krone 6,82 m lang und 6,17 m breit, Stamm 0,42 m am Fuß: der gemessene Baum; jeder Laubknochen behält die Ausdehnung seines Lappens." },
    simplified: { en: "Nine crystals instead of eighteen, one or two per foliage bone, each the same chamfered body in all three views; the two trunk lights are one line over the seam.", de: "Neun Kristalle statt achtzehn, je Laubknochen einer oder zwei, jeder in allen drei Ansichten derselbe gefaste Körper; die zwei Stammlichter sind eine Linie über die Fuge." },
    omitted: { en: "Wire-outline ghost shards, five of twelve fruit, two of eight loose shards.", de: "Geisterscherben als Drahtumriss, fünf von zwölf Früchten, zwei von acht losen Scherben." },
  });

  const m = new Model(FOLDER, 100, MATERIALS);
  m.plan("root-plate", "pad", "hull-deep", octagon(0, 0, 0.62), 0, 0.08)
    .plan("root-plate", "pad-shoulder", "hull-deep", octagon(0, 0, 0.62), 0.08, 0.16, { taper: [1, 0.87] })
    .plan("root-plate", "pad-light", "cyan", octagon(0, 0, 0.63), 0.045, 0.095)
    .plan("root-plate", "flare", "hull", octagon(0, 0, 0.45), 0.16, 0.4, { taper: [1, 0.467] })
    .plan("trunk", "trunk-core", "hull-deep", octagon(0, 0, 0.1), 0.38, 1.64)
    .plan("trunk", "trunk-0", "hull", octagon(0, 0, 0.21), 0.43, 0.96, { taper: [1, 0.93] })
    .plan("trunk", "trunk-1", "hull", octagon(0, 0, 0.195), 1.02, 1.6, { taper: [1, 0.872] })
    .plan("trunk", "trunk-light-ahead", "cyan", box(-0.22, -0.022, 0.22, 0.022), 0.52, 1.48, { taper: [1, 0.82] })
    .plan("trunk", "trunk-light-across", "cyan", box(-0.022, -0.22, 0.022, 0.22), 0.52, 1.48, { taper: [1, 0.82] })
    .plan("trunk", "fork-node", "cyan", octagon(0, 0, 0.19), 1.595, 1.645)
    .strut("ld", "leader", "hull", [0, 1.62, 0], [-0.02, 3.8, 0], octagon(0, 0, 0.15), { taper: [1, 0.6] })
    .strut("ld-b", "leader-top", "hull", [-0.02, 3.78, 0], [-0.045, 5.3, 0], octagon(0, 0, 0.085), { taper: [1, 0.45] });
  for (const [bone, a, b, r0, r1] of BRANCHES) m.strut(bone, `branch-${bone.slice(3)}`, "hull", a, b, octagon(0, 0, r0), { taper: [1, r1 / r0] });
  crown3d(m, crystals, fruit, loose, { belts: true, fruitR: 0.085, tier: TIER });
  m.turned("ld-b", "core-ring", "cyan", [-0.045, 6.385, 0], [0, 1, 0], [[0, 0.19], [0, 0.26], [0.03, 0.26], [0.03, 0.19], [0, 0.19]])
    .plan("ld-b", "core-node", "glow", octagon(-0.045, 0, 0.08), 6.19, 6.42);
  m.write({
    essence: { en: "The crystal tree in 67 solids: an octagonal pad with a cyan band, a trunk pylon in two plates on a dark core with crossed cyan light fins and a lit fork collar, eight octagonal branch struts, nine chamfered crystals of keel, body and crown tier (dark teal inside, hologram teal with a cyan belt outside), seven magenta fruit gems, six loose shards, and a cyan light ring over a white core node at the top.", de: "Der Kristallbaum in 67 Körpern: ein achteckiger Teller mit Cyanband, ein Stammpylon aus zwei Platten auf dunklem Kern mit gekreuzten cyanfarbenen Lichtfinnen und leuchtendem Gabelkragen, acht achteckige Aststreben, neun gefaste Kristalle aus Kiel-, Körper- und Kronenstufe (innen dunkles Petrol, außen Hologramm-Petrol mit Cyangürtel), sieben magentafarbene Fruchtjuwelen, sechs lose Scherben und ein cyanfarbener Lichtring über einem weißen Kernknoten an der Spitze." },
    proportions: { en: "As drawn at 1:100: 6.40 m tall, crown 6.82 × 6.17 m.", de: "Wie bei 1:100 gezeichnet: 6,40 m hoch, Krone 6,82 × 6,17 m." },
    simplified: { en: "Loose shards are octagonal prisms instead of double pyramids; one pair of light fins runs over both trunk plates.", de: "Lose Scherben sind achteckige Prismen statt Doppelpyramiden; ein Lichtfinnenpaar läuft über beide Stammplatten." },
    omitted: { en: "Nine crystals, seven fruit and four loose shards of the 1:50 body; facet seams have no volume.", de: "Neun Kristalle, sieben Früchte und vier lose Scherben des Körpers von 1:50; Facettenfugen haben kein Volumen." },
  });
}

function module(): void {
  const crystals: readonly Crystal[] = [
    ["fol-core-low", "core-low", "visor", [-1.9, 1.95], [2.66, 4.1], [-2.3, 1.8], 0.6],
    ["fol-core-up", "core-up", "visor", [-1.5, 1.7], [3.9, 5.3], [-1.6, 2.05], 0.5],
    ["fol-w1", "w1", "holo", [-3.429, -0.5], [2.3, 4.3], [-3.083, 2.9], 0.7],
    ["fol-e1", "e1", "holo", [0.6, 3.39], [2.3, 4.42], [-2.89, 3.083], 0.7],
    ["fol-w2", "w2", "holo", [-2.8, -0.15], [3.9, 5.97], [-0.55, 2.95], 0.55],
    ["fol-e2", "e2", "holo", [0.4, 2.738], [3.85, 6.17], [-2.97, 0.3], 0.55],
    ["fol-top", "top", "holo", [-1.7, 1.8], [4.95, 6.396], [-2.09, 2.05], 0.6],
  ];
  const fruit: readonly Fruit[] = [["fol-w1", -3.429, 3.3, 0.3, "ep"], ["fol-e1", 3.39, 3.3, -0.3, "efp"], ["fol-e2", 1.6, 5, -2.97, "efp"]];
  const loose: readonly Loose[] = [["fol-w1", -3.3, 4.48, 0.9, 0.12], ["fol-e1", 3.25, 4.6, -0.8, 0.12], ["fol-top", -1.92, 6.2, -1.9, 0.12]];
  const d = new Drawing(FOLDER, 200);
  for (const view of ["elevation", "front"] as const) {
    d.on(view)
      .plate("root-plate", "pad", "hull-deep", 1, both([[0.62, 0], [0.62, 0.08], [0.54, 0.16]]))
      .strip("root-plate", "pad-light", "cyan", 1.2, box(-0.5, 0.04, 0.5, 0.1))
      .plate("root-plate", "flare", "hull", 1.1, both([[0.45, 0.16], [0.21, 0.4]]))
      .plate("trunk", "trunk", "hull", 1.5, both([[0.21, 0.4], [0.17, 1.62]]))
      .strip("trunk", "trunk-light", "cyan", 1.7, box(-0.025, 0.55, 0.025, 1.45))
      .plate("ld", "leader", "hull", 1.3, [[-0.15, 1.62], [0.15, 1.62], [0.07, 3.8], [-0.11, 3.8]])
      .plate("ld-b", "leader-top", "hull", 1.3, [[-0.1, 3.8], [0.06, 3.8], [0, 5.3], [-0.08, 5.3]]);
    for (const [bone, a, b, r0, r1] of BRANCHES.slice(0, 4)) d.plate(bone, `branch-${bone.slice(3)}`, "hull", 1.33, strut(view === "elevation" ? [a[0], a[1]] : [a[2], a[1]], view === "elevation" ? [b[0], b[1]] : [b[2], b[1]], r0, r1));
  }
  const look = { facets: false, hatch: false, fruitR: 0.1, tier: TIER, body: false };
  crown2d(d, "elevation", crystals, ["core-low", "core-up", "e1", "w1", "w2", "e2", "top"], fruit, loose, look);
  crown2d(d, "front", crystals, ["w1", "w2", "core-low", "core-up", "top", "e2", "e1"], fruit, loose, look);
  crown2d(d, "plan", crystals, ["core-low", "w1", "e1", "core-up", "w2", "e2", "top"], fruit, loose, look);
  d.plate("root-plate", "pad", "hull-deep", 0.5, octagon(0, 0, 0.62))
    .plate("trunk", "trunk", "hull", 0.6, octagon(0, 0, 0.21))
    .ring("ld-b", "core-ring", "cyan", 6.5, [-0.045, 0], 0.3, 0.2, "detail")
    .strip("ld-b", "core-node", "glow", 6.6, octagon(-0.045, 0, 0.1));
  d.write({
    essence: { en: "The crystal tree at module level: a pad with a cyan strip, one trunk plate with a cyan light line, the leader and four branch struts, and a crown of seven chamfered crystals, one per foliage bone (dark teal core, hologram teal outside), with three magenta fruit gems and three loose shards hovering at the rim.", de: "Der Kristallbaum auf Modulebene: ein Teller mit Cyanstreifen, eine Stammplatte mit cyanfarbener Lichtlinie, der Leittrieb und vier Aststreben und eine Krone aus sieben gefasten Kristallen, je Laubknochen einer (dunkler Petrolkern, außen Hologramm-Petrol), mit drei magentafarbenen Fruchtjuwelen und drei losen Scherben, die am Rand schweben." },
    proportions: { en: "6.40 m tall, crown 6.82 × 6.17 m; fruit gems 0.2 m and loose shards 0.24 m across (1 mm and 1.2 mm on paper), light line 50 mm.", de: "6,40 m hoch, Krone 6,82 × 6,17 m; Fruchtjuwelen 0,2 m und lose Scherben 0,24 m groß (1 mm und 1,2 mm auf dem Papier), Lichtlinie 50 mm." },
    simplified: { en: "One crystal per foliage bone; the trunk is one plate without core or seam; panes are plain.", de: "Je Laubknochen ein Kristall; der Stamm ist eine Platte ohne Kern und Fuge; die Scheiben sind glatt." },
    omitted: { en: "Outer branch struts, fork light, scan lines, facet seams, four fruit and three loose shards.", de: "Äußere Aststreben, Gabellicht, Scanlinien, Facettenfugen, vier Früchte und drei lose Scherben." },
  });

  const m = new Model(FOLDER, 200, MATERIALS);
  m.plan("root-plate", "pad", "hull-deep", octagon(0, 0, 0.62), 0, 0.08)
    .plan("root-plate", "pad-shoulder", "hull-deep", octagon(0, 0, 0.62), 0.08, 0.16, { taper: [1, 0.87] })
    .plan("root-plate", "pad-light", "cyan", octagon(0, 0, 0.64), 0.04, 0.1)
    .plan("root-plate", "flare", "hull", octagon(0, 0, 0.45), 0.16, 0.4, { taper: [1, 0.467] })
    .plan("trunk", "trunk", "hull", octagon(0, 0, 0.21), 0.4, 1.62, { taper: [1, 0.81] })
    .plan("trunk", "trunk-light-ahead", "cyan", box(-0.23, -0.025, 0.23, 0.025), 0.55, 1.45, { taper: [1, 0.83] })
    .plan("trunk", "trunk-light-across", "cyan", box(-0.025, -0.23, 0.025, 0.23), 0.55, 1.45, { taper: [1, 0.83] })
    .strut("ld", "leader", "hull", [0, 1.6, 0], [-0.02, 3.8, 0], octagon(0, 0, 0.15), { taper: [1, 0.6] })
    .strut("ld-b", "leader-top", "hull", [-0.02, 3.78, 0], [-0.045, 5.3, 0], octagon(0, 0, 0.085), { taper: [1, 0.45] });
  for (const [bone, a, b, r0, r1] of BRANCHES.slice(0, 4)) m.strut(bone, `branch-${bone.slice(3)}`, "hull", a, b, octagon(0, 0, r0), { taper: [1, r1 / r0] });
  crown3d(m, crystals, fruit, loose, { belts: false, fruitR: 0.1, tier: TIER });
  m.turned("ld-b", "core-ring", "cyan", [-0.045, 6.385, 0], [0, 1, 0], [[0, 0.2], [0, 0.3], [0.04, 0.3], [0.04, 0.2], [0, 0.2]])
    .plan("ld-b", "core-node", "glow", octagon(-0.045, 0, 0.1), 6.19, 6.43);
  m.write({
    essence: { en: "The crystal tree in 42 solids: pad with cyan band, trunk plate with crossed light fins, leader, four octagonal branch struts, seven chamfered crystals in three tiers, three fruit gems, three loose shards and the cyan light ring over its white node at the top.", de: "Der Kristallbaum in 42 Körpern: Teller mit Cyanband, Stammplatte mit gekreuzten Lichtfinnen, Leittrieb, vier achteckige Aststreben, sieben gefaste Kristalle in drei Stufen, drei Fruchtjuwelen, drei lose Scherben und der cyanfarbene Lichtring über seinem weißen Knoten an der Spitze." },
    proportions: { en: "As drawn at 1:200: 6.40 m tall, crown 6.82 × 6.17 m.", de: "Wie bei 1:200 gezeichnet: 6,40 m hoch, Krone 6,82 × 6,17 m." },
    simplified: { en: "Crystals carry no belt; the trunk is one tapered octagon.", de: "Kristalle tragen keinen Gürtel; der Stamm ist ein verjüngtes Achteck." },
    omitted: { en: "Outer branch struts, fork collar, trunk core, belts.", de: "Äußere Aststreben, Gabelkragen, Stammkern, Gürtel." },
  });
}

function glyph(): void {
  const KEEL: Crystal = ["ld", "keel", "visor", [-2.4, 2.4], [2.3, 3.5], [-2.2, 2.2], 0.8];
  const CROWN: Crystal = ["ld", "crown", "holo", [-3.329, 3.29], [2.9, 6.396], [-2.983, 2.983], 1.1];
  const tier = 0.75;
  const d = new Drawing(FOLDER, 500);
  for (const view of ["elevation", "front"] as const) {
    const span = view === "elevation" ? CROWN[3] : CROWN[5];
    d.on(view)
      .plate("root-plate", "pad", "hull-deep", 1, both([[0.62, 0], [0.62, 0.06], [0.5, 0.18]]))
      .plate("trunk", "trunk", "hull", 1.5, both([[0.3, 0.18], [0.2, 1.62]]))
      .plate("ld", "leader", "hull", 1.3, [[-0.16, 1.6], [0.16, 1.6], [0.1, 3], [-0.12, 3]])
      .plate("ld", "shard-keel", "visor", 2, [[-1.7, 2.3], [1.7, 2.3], [view === "elevation" ? 2.4 : 2.2, 3], [view === "elevation" ? 2.4 : 2.2, 3.5], [view === "elevation" ? -2.4 : -2.2, 3.5], [view === "elevation" ? -2.4 : -2.2, 3]])
      .plate("ld", "shard-crown", "holo", 2.1, facet(span, CROWN[4], tier))
      .plate("ld", "crown-belt", "cyan", 2.2, box(span[0] - 0.1, 4.57, span[1] + 0.1, 4.73))
      .plate("ld", "fruit", "magenta", 7, diamond(view === "elevation" ? 1.8 : -2.983, 3.9, 0.15));
  }
  d.on("plan")
    .plate("root-plate", "pad", "hull-deep", 0.5, octagon(0, 0, 0.62))
    .plate("trunk", "trunk", "hull", 0.6, octagon(0, 0, 0.3))
    .plate("ld", "shard-keel", "visor", 1, box(-2.4, -2.2, 2.4, 2.2, 0.8))
    .plate("ld", "crown-belt", "cyan", 1.9, box(-3.429, -3.083, 3.39, 3.083, 1.14))
    .plate("ld", "shard-crown", "holo", 2, box(-3.329, -2.983, 3.29, 2.983, 1.1))
    .plate("ld", "fruit", "magenta", 7, diamond(1.8, -2.983, 0.15));
  d.write({
    essence: { en: "The crystal tree as a glyph: a navy trunk pylon on its pad and one faceted hologram crystal for the crown, with a darker keel below it, a cyan belt of light round its middle and one magenta fruit gem on its near face.", de: "Der Kristallbaum als Zeichen: ein marineblauer Stammpylon auf seinem Teller und ein facettierter Hologrammkristall als Krone, darunter ein dunklerer Kiel, um die Mitte ein cyanfarbener Lichtgürtel und auf der nahen Fläche ein magentafarbenes Fruchtjuwel." },
    proportions: { en: "6.40 m tall, crown 6.82 × 6.17 m over the belt; trunk 0.6 to 0.4 m (1.2 to 0.8 mm on paper), belt 0.16 m, fruit gem 0.3 m.", de: "6,40 m hoch, Krone 6,82 × 6,17 m über den Gürtel; Stamm 0,6 auf 0,4 m (1,2 auf 0,8 mm auf dem Papier), Gürtel 0,16 m, Fruchtjuwel 0,3 m." },
    simplified: { en: "Seven crystals are one, bound to the leader like the realistic crown of this scale; the fruit of the tree are one gem; trunk and flare are one plate.", de: "Sieben Kristalle sind einer, wie die realistische Krone dieses Maßstabs am Leittrieb gebunden; die Früchte des Baums sind ein Juwel; Stamm und Wurzelanlauf sind eine Platte." },
    omitted: { en: "Branch struts, loose shards, light line of the trunk, pad strip, top ring.", de: "Aststreben, lose Scherben, Lichtlinie des Stamms, Tellerstreifen, Spitzenring." },
  });

  const m = new Model(FOLDER, 500, MATERIALS);
  const body = { role: "body" as const };
  m.plan("root-plate", "pad", "hull-deep", octagon(0, 0, 0.62), 0, 0.06)
    .plan("root-plate", "pad-shoulder", "hull-deep", octagon(0, 0, 0.62), 0.06, 0.18, { taper: [1, 0.806] })
    .plan("trunk", "trunk", "hull", octagon(0, 0, 0.3), 0.18, 1.62, { taper: [1, 0.667] })
    .strut("ld", "leader", "hull", [0, 1.6, 0], [-0.01, 3, 0], octagon(0, 0, 0.16), { taper: [1, 0.7] })
    .plan("ld", "shard-keel-foot", "visor", box(-2.4, -2.2, 2.4, 2.2, KEEL[6]), 2.3, 3, { ...body, taper: [0.708, 1] })
    .plan("ld", "shard-keel", "visor", box(-2.4, -2.2, 2.4, 2.2, KEEL[6]), 3, 3.5, body);
  const outline = box(CROWN[3][0], CROWN[5][0], CROWN[3][1], CROWN[5][1], CROWN[6]);
  m.plan("ld", "shard-crown-keel", "holo", outline, 2.9, 2.9 + tier, { ...body, taper: [TAPER, 1] })
    .plan("ld", "shard-crown", "holo", outline, 2.9 + tier, 6.396 - tier, body)
    .plan("ld", "shard-crown-crown", "holo", outline, 6.396 - tier, 6.396, { ...body, taper: [1, TAPER] })
    .plan("ld", "crown-belt", "cyan", box(-3.429, -3.083, 3.39, 3.083, 1.14), 4.57, 4.73, body)
    .turned("ld", "fruit", "magenta", [1.8, 3.9, -2.983], [0, 1, 0], [[-0.17, 0], [0, 0.15], [0.17, 0]], body);
  m.write({
    essence: { en: "The crystal tree in eleven solids: pad, tapered octagonal trunk, leader, a dark keel, one hologram crystal in three tiers with a cyan belt, and one magenta fruit gem.", de: "Der Kristallbaum in elf Körpern: Teller, verjüngter achteckiger Stamm, Leittrieb, ein dunkler Kiel, ein Hologrammkristall in drei Stufen mit Cyangürtel und ein magentafarbenes Fruchtjuwel." },
    proportions: { en: "As drawn at 1:500: 6.40 m tall, crown 6.82 × 6.17 m over the belt.", de: "Wie bei 1:500 gezeichnet: 6,40 m hoch, Krone 6,82 × 6,17 m über den Gürtel." },
    simplified: { en: "The belt stands 0.1 m proud of the crystal so it shows in plan; everything hangs on root plate, trunk and leader.", de: "Der Gürtel steht 0,1 m vor dem Kristall, damit er im Grundriss sichtbar ist; alles hängt an Wurzelteller, Stamm und Leittrieb." },
    omitted: { en: "Branches, loose shards, lights of trunk and pad, top ring.", de: "Äste, lose Scherben, Lichter von Stamm und Teller, Spitzenring." },
  });
}

/** 🌳️ Writes the scales asked for. */
export function appleTree(scales: readonly Scale[]): void {
  if (scales.includes(100)) panel();
  if (scales.includes(200)) module();
  if (scales.includes(500)) glyph();
}
