/** 🌳️ The apple tree, modelled futuristic: a segmented trunk pylon, faceted branch struts and a crown of chamfered hologram crystals with lit belts, magenta fruit gems, loose shards hovering at the rim and a light ring above the top. */
import { Model, box, octagon } from "./🧰️board.ts";
import type { P } from "./🧰️board.ts";

type Span = readonly [number, number];
type Shard = readonly [bone: string, name: string, swatch: "visor" | "holo", x: Span, y: Span, z: Span, chamfer: number];

export function appleTree(): void {
  const m = new Model("🌳️vegetation/apple-tree", { "hull-deep": "apple-wood", hull: "apple-bark", "hull-lift": "apple-bark-young", visor: "apple-leaf-shade", holo: "apple-leaf-sun", cyan: "apple-twig", magenta: "apple-fruit", glow: "apple-twig" });
  m.plan("root-plate", "pad", "hull-deep", octagon(0, 0, 0.62), 0, 0.08)
    .plan("root-plate", "pad-shoulder", "hull-deep", octagon(0, 0, 0.62), 0.08, 0.16, { taper: [1, 0.87] })
    .plan("root-plate", "pad-light", "cyan", octagon(0, 0, 0.626), 0.046, 0.076)
    .plan("root-plate", "flare", "hull", octagon(0, 0, 0.45), 0.16, 0.4, { taper: [1, 0.467] })
    .plan("trunk", "trunk-core", "hull-deep", octagon(0, 0, 0.1), 0.38, 1.64)
    .plan("trunk", "trunk-0", "hull", octagon(0, 0, 0.21), 0.43, 0.96, { taper: [1, 0.93] })
    .plan("trunk", "trunk-light-0-ahead", "cyan", box(-0.2135, -0.022, 0.2135, 0.022), 0.52, 0.88, { taper: [1, 0.952] })
    .plan("trunk", "trunk-light-0-across", "cyan", box(-0.022, -0.2135, 0.022, 0.2135), 0.52, 0.88, { taper: [1, 0.952] })
    .plan("trunk", "trunk-1", "hull", octagon(0, 0, 0.195), 1.02, 1.6, { taper: [1, 0.872] })
    .plan("trunk", "trunk-light-1-ahead", "cyan", box(-0.1976, -0.022, 0.1976, 0.022), 1.1, 1.48, { taper: [1, 0.917] })
    .plan("trunk", "trunk-light-1-across", "cyan", box(-0.022, -0.1976, 0.022, 0.1976), 1.1, 1.48, { taper: [1, 0.917] })
    .plan("trunk", "fork-node", "cyan", octagon(0, 0, 0.19), 1.595, 1.645)
    .strut("ld", "leader", "hull", [0, 1.62, 0], [-0.02, 3.8, 0], octagon(0, 0, 0.15), { taper: [1, 0.6] })
    .strut("ld-b", "leader-top", "hull", [-0.02, 3.78, 0], [-0.045, 5.3, 0], octagon(0, 0, 0.085), { taper: [1, 0.45] });
  const branches: readonly (readonly [string, P, P, number, number])[] = [
    ["sc-w1a", [0, 1.55, 0], [-1.379, 2.707, -0.218], 0.085, 0.06],
    ["sc-w1b", [-1.379, 2.707, -0.218], [-2.944, 3.04, -0.218], 0.06, 0.035],
    ["sc-e1a", [0, 1.6, 0], [1.497, 2.77, 0.237], 0.085, 0.06],
    ["sc-e1b", [1.497, 2.77, 0.237], [3.062, 3.103, 0.237], 0.06, 0.035],
    ["sc-w2a", [-0.004, 2.1, 0], [-1.037, 4.0425, 0.778], 0.07, 0.05],
    ["sc-w2b", [-1.037, 4.0425, 0.778], [-2.098, 5.103, 0.778], 0.05, 0.03],
    ["sc-e2a", [-0.006, 2.3, 0], [1.002, 4.367, -0.76], 0.07, 0.05],
    ["sc-e2b", [1.002, 4.367, -0.76], [2.006, 5.482, -0.76], 0.05, 0.03],
  ];
  for (const [bone, a, b, r0, r1] of branches) m.strut(bone, `branch-${bone.slice(3)}`, "hull", a, b, octagon(0, 0, r0), { taper: [1, r1 / r0] });
  const shards: readonly Shard[] = [
    ["fol-core-low", "core-low-w", "visor", [-1.9, 0.1], [2.75, 4.1], [-2.3, 0.6], 0.5],
    ["fol-core-low", "core-low-e", "visor", [-0.3, 2.17], [2.66, 4], [-0.9, 1.8], 0.5],
    ["fol-core-up", "core-up-w", "visor", [-1.5, 0.4], [3.9, 5.3], [-1.6, 0.9], 0.45],
    ["fol-core-up", "core-up-e", "visor", [-0.2, 1.9], [4.1, 5.2], [-0.5, 2.05], 0.45],
    ["fol-w1", "w1-rim", "holo", [-3.429, -1.3], [2.6, 4.2], [-1.6, 1.4], 0.6],
    ["fol-w1", "w1-south", "holo", [-2.9, 0.3], [2.5, 4.3], [-3.083, -0.9], 0.6],
    ["fol-w1", "w1-north", "holo", [-2.8, 0.2], [2.5, 4.41], [0.7, 2.9], 0.6],
    ["fol-w1", "w1-low", "visor", [-2.5, -0.35], [2.28, 3.5], [-1, 0.9], 0.45],
    ["fol-e1", "e1-rim", "holo", [0.9, 3.391], [2.3, 3.9], [-1.5, 1.6], 0.6],
    ["fol-e1", "e1-south", "holo", [-0.4, 2.7], [2.3, 3.9], [-2.89, -0.8], 0.55],
    ["fol-e1", "e1-north", "holo", [-0.3, 2.9], [2.4, 4.1], [0.9, 3.083], 0.6],
    ["fol-e1", "e1-high", "visor", [1.2, 3.1], [2.9, 4.42], [-1.2, 1.4], 0.5],
    ["fol-w2", "w2-rim", "visor", [-2.8, -0.6], [3.9, 5.5], [-0.55, 2.2], 0.55],
    ["fol-w2", "w2-north", "holo", [-2.2, -0.15], [4.4, 5.97], [1, 2.95], 0.5],
    ["fol-e2", "e2-rim", "visor", [0.6, 2.738], [3.85, 5.6], [-2.97, -0.6], 0.55],
    ["fol-e2", "e2-high", "holo", [0.15, 2], [4.8, 6.17], [-2.2, 0.45], 0.5],
    ["fol-top", "top-w", "holo", [-1.7, 0.5], [4.95, 6.2], [-2.09, 1.2], 0.55],
    ["fol-top", "top-e", "holo", [-0.6, 1.8], [5.3, 6.396], [-0.9, 2.05], 0.55],
  ];
  for (const [bone, name, swatch, [x0, x1], [y0, y1], [z0, z1], c] of shards) {
    const outline = box(x0, z0, x1, z1, c), tier = 0.38, body = { role: "body" as const };
    m.plan(bone, `shard-${name}-keel`, swatch, outline, y0, y0 + tier, { ...body, taper: [0.72, 1] })
      .plan(bone, `shard-${name}`, swatch, outline, y0 + tier, y1 - tier, body)
      .plan(bone, `shard-${name}-crown`, swatch, outline, y1 - tier, y1, { ...body, taper: [1, 0.72] });
    if (swatch === "holo") m.plan(bone, `shard-${name}-belt`, "cyan", box(x0 - 0.012, z0 - 0.012, x1 + 0.012, z1 + 0.012, c), (y0 + y1) / 2 - 0.025, (y0 + y1) / 2 + 0.025);
  }
  const fruit: readonly (readonly [string, number, number, number])[] = [
    ["fol-w1", -3.39, 3.3, 0.3], ["fol-w1", -1.7, 3.2, -3.04], ["fol-w1", -1.3, 3.75, 2.94], ["fol-e1", 3.35, 3.4, -0.3], ["fol-e1", 1.6, 3.5, 3.04], ["fol-e1", 1.2, 3.35, -2.93],
    ["fol-e2", 2.78, 4.45, -1.8], ["fol-e2", 1.6, 5, -3.01], ["fol-e2", 1.1, 5.8, 0.49], ["fol-top", -1.74, 5.85, -0.5], ["fol-top", 1.84, 6.05, 0.6], ["fol-w2", -2.84, 4.4, 0.8], ["fol-w2", -1.2, 5.5, 2.99], ["fol-core-low", 0.6, 2.58, 0.5],
  ];
  fruit.forEach(([bone, x, y, z], i) => m.turned(bone, `fruit-${i}`, "magenta", [x, y, z], [0, 1, 0], [[-0.1, 0], [0, 0.085], [0.1, 0]], { role: "body" }));
  const loose: readonly (readonly [string, number, number, number, number])[] = [
    ["fol-w1", -3.3, 4.3, 0.9, 0.12], ["fol-w1", -3.32, 2.45, -0.6, 0.09], ["fol-e1", 3.25, 4.25, -0.8, 0.12], ["fol-e1", 3.27, 2.5, 0.7, 0.09], ["fol-w2", -2.6, 5.75, 2.3, 0.1], ["fol-e2", 2.55, 5.95, -2.4, 0.11],
    ["fol-top", -1.6, 6.2, -1.9, 0.1], ["fol-top", 1.7, 6.2, 1.9, 0.09], ["fol-w1", -0.9, 2.45, -2.95, 0.09], ["fol-e1", 0.9, 2.5, 2.95, 0.09],
  ];
  loose.forEach(([bone, x, y, z, r], i) => {
    m.plan(bone, `loose-${i}-keel`, "holo", octagon(x, z, r), y - r, y, { role: "body", taper: [0.25, 1] }).plan(bone, `loose-${i}`, "holo", octagon(x, z, r), y, y + r, { role: "body", taper: [1, 0.25] });
  });
  m.turned("ld-b", "core-ring", "cyan", [-0.045, 6.385, 0], [0, 1, 0], [[0, 0.19], [0, 0.26], [0.03, 0.26], [0.03, 0.19], [0, 0.19]])
    .plan("ld-b", "core-node", "glow", octagon(-0.045, 0, 0.08), 6.19, 6.42);
  m.write({
    essence: { en: "A tree as a projection: a chamfered pad with a cyan service band, an octagonal trunk pylon in two plates on a dark core with light lines on four faces and a lit fork collar, straight octagonal branch struts, and a crown of eighteen chamfered crystals, dark teal inside and hologram teal outside, each outer one with a glowing cyan belt; magenta fruit gems sit on the crystal faces, loose shards hover at the rim and a cyan light ring hovers over a white core node at the top.", de: "Ein Baum als Projektion: gefaster Teller mit cyanfarbenem Wartungsband, achteckiger Stammpylon aus zwei Platten auf dunklem Kern mit Lichtlinien auf vier Seiten und beleuchtetem Gabelkragen, gerade achteckige Aststreben und eine Krone aus achtzehn gefasten Kristallen, innen dunkles, aussen holografisches Petrol, die äusseren je mit leuchtendem cyanfarbenem Gürtel; magentafarbene Fruchtsteine sitzen auf den Kristallflächen, lose Splitter schweben am Rand und ein cyanfarbener Lichtring schwebt über einem weissen Kernknoten an der Spitze." },
    proportions: { en: "Height 6.40 m, crown 6.82 × 6.17 m from 2.28 m up, trunk 0.42 m at the base as drawn; every crystal takes the extent of one drawn shard in all three views and is chamfered in plan and in height.", de: "Höhe 6,40 m, Krone 6,82 × 6,17 m ab 2,28 m, Stamm 0,42 m am Fuss wie gezeichnet; jeder Kristall hat die Ausdehnung eines gezeichneten Splitters in allen drei Ansichten und ist im Grundriss und in der Höhe gefast." },
    simplified: { en: "The foliage of each of the seven foliage bones is two to four crystals; fruit is a double cone; branches end inside the crystals.", de: "Das Laub jedes der sieben Laubknochen besteht aus zwei bis vier Kristallen; die Frucht ist ein Doppelkegel; die Äste enden in den Kristallen." },
    omitted: { en: "Spurs, twigs, single leaves, bark texture, and the wire-outline ghost shards and facet lines of the drawing (lines without volume).", de: "Fruchtholz, Zweige, einzelne Blätter, Rindenstruktur sowie die Drahtumriss-Geistersplitter und Facettenlinien der Zeichnung (Linien ohne Volumen)." },
  });
}
