/** 🌳️ The apple tree, hand-drawn futuristic: a segmented trunk pylon, straight branch struts and a canopy of chamfered hologram shards with magenta fruit diamonds and loose shards hovering at the rim. */
import { Drawing, both, box, octagon } from "./🧰️board.ts";
import type { V } from "./🧰️board.ts";

/** 📏️ A straight tapered strut from `a` to `b` with the half widths `wa` and `wb`. */
function strut(a: V, b: V, wa: number, wb: number): V[] {
  const length = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const nx = -(b[1] - a[1]) / length, ny = (b[0] - a[0]) / length;
  return [[a[0] + nx * wa, a[1] + ny * wa], [a[0] - nx * wa, a[1] - ny * wa], [b[0] - nx * wb, b[1] - ny * wb], [b[0] + nx * wb, b[1] + ny * wb]];
}
const diamond = (x: number, y: number, r = 0.085): V[] => [[x - r, y], [x, y - r], [x + r, y], [x, y + r]];
const loop = (points: readonly V[]): V[] => [...points, points[0]!];
type Shard = readonly [bone: string, swatch: string, z: number, x0: number, y0: number, x1: number, y1: number, chamfers: readonly [number, number, number, number]];
type Fruit = readonly [bone: string, x: number, y: number];

export function appleTree(): void {
  const d = new Drawing("🌳️vegetation/apple-tree");
  for (const view of ["elevation", "front"] as const) {
    d.on(view)
      .plate("root-plate", "pad", "hull-deep", 1, both([[0.62, 0], [0.62, 0.08], [0.54, 0.16]]))
      .strip("root-plate", "pad-light", "cyan", 1.2, box(-0.5, 0.05, 0.5, 0.09))
      .plate("root-plate", "flare", "hull", 1.1, both([[0.45, 0.16], [0.21, 0.4]]))
      .plate("trunk", "trunk-core", "hull-deep", 1.4, box(-0.07, 0.4, 0.07, 1.62))
      .plate("trunk", "trunk-0", "hull", 1.5, both([[0.21, 0.43], [0.195, 0.96]]))
      .plate("trunk", "trunk-1", "hull", 1.5, both([[0.195, 1.02], [0.17, 1.6]]))
      .strip("trunk", "trunk-light-0", "cyan", 1.7, box(-0.022, 0.52, 0.022, 0.88))
      .strip("trunk", "trunk-light-1", "cyan", 1.7, box(-0.022, 1.1, 0.022, 1.48))
      .plate("ld", "leader", "hull", 1.3, [[-0.15, 1.64], [0.15, 1.64], [0.07, 3.8], [-0.11, 3.8]])
      .plate("ld-b", "leader-top", "hull", 1.3, [[-0.1, 3.8], [0.06, 3.8], [-0.01, 5.3], [-0.08, 5.3]]);
  }
  d.on("elevation")
    .plate("sc-w1a", "branch-w1a", "hull", 1.35, strut([0, 1.55], [-1.38, 2.7], 0.085, 0.06))
    .plate("sc-w1b", "branch-w1b", "hull", 1.35, strut([-1.38, 2.7], [-2.95, 3.02], 0.06, 0.035))
    .plate("sc-e1a", "branch-e1a", "hull", 1.35, strut([0, 1.6], [1.5, 2.76], 0.085, 0.06))
    .plate("sc-e1b", "branch-e1b", "hull", 1.35, strut([1.5, 2.76], [3.07, 3.08], 0.06, 0.035))
    .plate("sc-w2a", "branch-w2a", "hull", 1.32, strut([0, 2.1], [-1.04, 4.04], 0.07, 0.05))
    .plate("sc-w2b", "branch-w2b", "hull", 1.32, strut([-1.04, 4.04], [-2.11, 5.09], 0.05, 0.03))
    .plate("sc-e2a", "branch-e2a", "hull", 1.32, strut([0, 2.3], [1.01, 4.36], 0.07, 0.05))
    .plate("sc-e2b", "branch-e2b", "hull", 1.32, strut([1.01, 4.36], [2.03, 5.47], 0.05, 0.03))
    .strip("trunk", "fork-node", "cyan", 1.8, octagon(0, 1.6, 0.075));
  d.on("front")
    .plate("sc-w1a", "branch-w1a", "hull", 1.35, strut([0, 1.55], [-0.22, 2.7], 0.085, 0.06))
    .plate("sc-e1a", "branch-e1a", "hull", 1.35, strut([0, 1.6], [0.24, 2.76], 0.085, 0.06))
    .plate("sc-w2a", "branch-w2a", "hull", 1.32, strut([0, 2.1], [0.78, 4.04], 0.07, 0.05))
    .plate("sc-e2a", "branch-e2a", "hull", 1.32, strut([0, 2.3], [-0.76, 4.36], 0.07, 0.05))
    .strip("trunk", "fork-node", "cyan", 1.8, octagon(0, 1.6, 0.075));

  const elevation: readonly Shard[] = [
    ["fol-core-low", "visor", 2, -1.9, 2.75, 0.1, 4.1, [0.5, 0.4, 0.4, 0.5]],
    ["fol-core-low", "visor", 2.05, -0.3, 2.66, 1.95, 4, [0.45, 0.5, 0.5, 0.4]],
    ["fol-w2", "visor", 2.1, -2.8, 3.9, -1, 5.5, [0.5, 0.4, 0.5, 0.6]],
    ["fol-e1", "visor", 2.15, 1.2, 2.9, 3.1, 4.42, [0.4, 0.5, 0.6, 0.5]],
    ["fol-core-up", "visor", 2.3, -1.5, 3.9, 0.4, 5.3, [0.45, 0.4, 0.5, 0.5]],
    ["fol-core-up", "visor", 2.35, -0.2, 4.1, 1.7, 5.2, [0.4, 0.4, 0.4, 0.4]],
    ["fol-e1", "holo", 2.6, 0.9, 2.3, 3.39, 3.9, [0.5, 0.6, 0.6, 0.45]],
    ["fol-e1", "holo", 2.65, 0.3, 2.5, 1.8, 3.6, [0.4, 0.4, 0.4, 0.4]],
    ["fol-w2", "holo", 2.7, -2.2, 4.5, -0.15, 5.97, [0.45, 0.4, 0.55, 0.6]],
    ["fol-w1", "holo", 2.8, -3.429, 2.6, -1.3, 4.2, [0.55, 0.45, 0.5, 0.6]],
    ["fol-w1", "holo", 2.85, -2.5, 2.28, -0.35, 3.5, [0.45, 0.4, 0.45, 0.4]],
    ["fol-w1", "holo", 2.9, -2.3, 3.4, -0.6, 4.41, [0.3, 0.35, 0.4, 0.4]],
    ["fol-top", "holo", 3, -1.7, 4.95, 0.5, 6.2, [0.45, 0.4, 0.5, 0.55]],
    ["fol-top", "holo", 3.05, -0.4, 5.3, 1.8, 6.396, [0.4, 0.45, 0.55, 0.5]],
    ["fol-e2", "holo", 3.2, 0.6, 3.85, 2.738, 5.6, [0.5, 0.55, 0.6, 0.5]],
    ["fol-e2", "holo", 3.25, 0.15, 4.9, 2, 6.17, [0.4, 0.4, 0.5, 0.5]],
  ];
  const front: readonly Shard[] = [
    ["fol-w1", "visor", 2, -3.083, 2.6, -0.9, 4.3, [0.55, 0.45, 0.5, 0.6]],
    ["fol-w1", "visor", 2.05, 0.6, 2.5, 2.9, 4.41, [0.5, 0.55, 0.55, 0.45]],
    ["fol-core-low", "visor", 2.1, -2.3, 2.66, 1.8, 4.24, [0.5, 0.5, 0.5, 0.5]],
    ["fol-core-up", "visor", 2.2, -1.6, 3.78, 2.05, 5.3, [0.5, 0.5, 0.5, 0.5]],
    ["fol-e2", "visor", 2.5, -2.97, 3.9, -1.1, 5.5, [0.5, 0.4, 0.5, 0.6]],
    ["fol-w2", "visor", 2.55, 1, 3.85, 2.95, 5.4, [0.4, 0.5, 0.55, 0.45]],
    ["fol-e2", "holo", 2.6, -2.2, 4.7, 0.45, 6.17, [0.45, 0.4, 0.5, 0.55]],
    ["fol-w2", "holo", 2.65, -0.55, 4.6, 2.3, 5.97, [0.4, 0.45, 0.55, 0.5]],
    ["fol-top", "holo", 3, -2.09, 5, 0.3, 6.25, [0.45, 0.4, 0.5, 0.55]],
    ["fol-top", "holo", 3.05, -0.6, 5.25, 2.05, 6.385, [0.4, 0.45, 0.55, 0.5]],
    ["fol-e1", "holo", 3.2, -2.89, 2.3, -0.6, 3.9, [0.5, 0.45, 0.5, 0.55]],
    ["fol-e1", "holo", 3.22, -1.9, 3.3, 0.3, 4.42, [0.35, 0.35, 0.4, 0.4]],
    ["fol-e1", "holo", 3.25, -1.2, 2.5, 1.4, 3.6, [0.4, 0.4, 0.4, 0.4]],
    ["fol-e1", "holo", 3.3, 0.9, 2.4, 3.083, 4.1, [0.45, 0.55, 0.6, 0.45]],
  ];
  const plan: readonly Shard[] = [
    ["fol-core-low", "visor", 1, -2.16, -2.3, 2.17, 1.8, [0.8, 0.8, 0.8, 0.8]],
    ["fol-w1", "visor", 2, -3.427, -1.6, -0.6, 1.4, [0.8, 0.6, 0.6, 0.8]],
    ["fol-w1", "visor", 2.05, -2.9, -3.083, 0.3, -0.9, [0.7, 0.6, 0.5, 0.6]],
    ["fol-w1", "visor", 2.1, -2.8, 0.7, 0.2, 2.9, [0.6, 0.5, 0.7, 0.8]],
    ["fol-e1", "visor", 2.2, 0.5, -1.5, 3.391, 1.6, [0.6, 0.8, 0.8, 0.6]],
    ["fol-e1", "visor", 2.25, -0.4, -2.89, 2.7, -0.8, [0.6, 0.7, 0.5, 0.5]],
    ["fol-e1", "visor", 2.3, -0.3, 0.9, 2.9, 3.083, [0.5, 0.6, 0.8, 0.7]],
    ["fol-w2", "holo", 3, -2.8, -0.55, -0.6, 2.2, [0.6, 0.5, 0.6, 0.7]],
    ["fol-w2", "holo", 3.05, -2.2, 1, -0.15, 2.95, [0.5, 0.45, 0.6, 0.6]],
    ["fol-e2", "holo", 3.1, 0.6, -2.97, 2.738, -0.6, [0.6, 0.7, 0.6, 0.5]],
    ["fol-e2", "holo", 3.15, 0.15, -2.2, 2, 0.45, [0.5, 0.5, 0.5, 0.5]],
    ["fol-core-up", "holo", 4, -1.9, -1.6, 1.9, 2.05, [0.7, 0.7, 0.7, 0.7]],
    ["fol-top", "holo", 5, -1.7, -2.09, 0.5, 1.2, [0.6, 0.6, 0.6, 0.7]],
    ["fol-top", "holo", 5.05, -0.6, -0.9, 1.8, 2.05, [0.6, 0.6, 0.7, 0.6]],
  ];
  const ghosts: Record<"elevation" | "front" | "plan", readonly (readonly [string, number, number, number, number, number])[]> = {
    elevation: [["fol-w1", -3.3, 3.75, -2.35, 4.41, 0.25], ["fol-e2", 1.9, 5.3, 2.738, 6.1, 0.25], ["fol-e1", 2.4, 3.7, 3.39, 4.42, 0.25]],
    front: [["fol-w1", -3.083, 3.8, -2.2, 4.41, 0.25], ["fol-w2", 2.1, 5.2, 2.95, 5.97, 0.25], ["fol-e1", 2.2, 3.75, 3.083, 4.42, 0.25]],
    plan: [["fol-w1", -3.427, 1.9, -2.5, 2.9, 0.3], ["fol-e1", 2.5, -2.89, 3.391, -1.9, 0.3], ["fol-e1", 2.6, 2.1, 3.391, 3.083, 0.3]],
  };
  const shards = { elevation, front, plan };
  const fruit: Record<"elevation" | "front" | "plan", readonly Fruit[]> = {
    elevation: [["fol-w1", -2.9, 3.3], ["fol-w1", -1.7, 2.55], ["fol-w1", -0.75, 3.55], ["fol-e2", 1.1, 4.1], ["fol-e2", 2.4, 5.2], ["fol-e2", 0.5, 5.75], ["fol-top", -0.9, 6.1], ["fol-top", -1.3, 5.2], ["fol-e1", 2.95, 3.0], ["fol-e1", 2.3, 4.15], ["fol-w2", -2.45, 4.9], ["fol-core-low", 0.2, 2.9]],
    front: [["fol-e1", -2.4, 3.2], ["fol-e1", -0.9, 2.55], ["fol-e1", 0.6, 4.1], ["fol-e1", 2.6, 3.4], ["fol-e1", 1.5, 2.6], ["fol-top", -1.5, 5.3], ["fol-top", 0.9, 6.1], ["fol-top", -0.3, 5.2], ["fol-e2", -2.5, 5.0], ["fol-w2", 2.5, 4.8], ["fol-w2", 2.2, 5.6], ["fol-w1", -2.75, 4.0]],
    plan: [["fol-top", -1.1, 1.2], ["fol-top", 1.2, -0.3], ["fol-top", 0.1, -1.6], ["fol-w1", -2.9, -1.2], ["fol-w1", -2.6, 1.6], ["fol-e1", 2.9, 1.4], ["fol-e1", 2.6, -1.9], ["fol-e1", 0.6, 2.6], ["fol-w2", -2.2, 2.3], ["fol-e2", 2.2, -1.5], ["fol-e2", -0.5, -2.5], ["fol-w1", -1.3, -2.6]],
  };
  const loose: Record<"elevation" | "front" | "plan", readonly (readonly [string, number, number, number])[]> = {
    elevation: [["fol-w1", -3.25, 4.2, 0.12], ["fol-w1", -3.3, 2.5, 0.09], ["fol-e1", 3.2, 4.2, 0.12], ["fol-e1", 3.25, 2.55, 0.09], ["fol-w2", -2.6, 5.8, 0.1], ["fol-e2", 2.55, 6.0, 0.11], ["fol-top", -1.6, 6.2, 0.1], ["fol-top", 1.7, 6.25, 0.09]],
    front: [["fol-w1", -2.95, 4.25, 0.12], ["fol-w1", -2.95, 2.5, 0.09], ["fol-e1", 2.95, 4.25, 0.12], ["fol-e1", 2.95, 2.55, 0.09], ["fol-e2", -2.75, 5.95, 0.11], ["fol-w2", 2.75, 5.8, 0.1], ["fol-top", -1.95, 6.2, 0.1], ["fol-top", 1.9, 6.22, 0.09]],
    plan: [["fol-w1", -3.2, 2.7, 0.12], ["fol-w1", -3.2, -2.85, 0.1], ["fol-e1", 3.15, 2.85, 0.12], ["fol-e1", 3.2, -2.7, 0.1], ["fol-w1", -0.9, -2.95, 0.09], ["fol-e1", 0.9, 2.95, 0.09]],
  };
  for (const view of ["elevation", "front", "plan"] as const) {
    d.on(view);
    shards[view].forEach(([bone, swatch, z, x0, y0, x1, y1, c], i) => {
      const outline = box(x0, y0, x1, y1, c);
      if (swatch === "visor") {
        d.plate(bone, `shard-${i}`, swatch, z, outline);
        return;
      }
      const m = 0.27;
      d.pane(bone, `shard-${i}`, swatch, z, outline).seam(bone, `shard-${i}-facet`, "cyan", z + 0.02, loop(box(x0 + m, y0 + m, x1 - m, y1 - m, [c[0] * 0.6, c[1] * 0.6, c[2] * 0.6, c[3] * 0.6])), "texture");
    });
    ghosts[view].forEach(([bone, x0, y0, x1, y1, c], i) => d.seam(bone, `ghost-${i}`, "cyan", 5.5, loop(box(x0, y0, x1, y1, c))));
    loose[view].forEach(([bone, x, y, r], i) => d.pane(bone, `loose-${i}`, "holo", 6, octagon(x, y, r), null));
    fruit[view].forEach(([bone, x, y], i) => d.strip(bone, `fruit-${i}`, "magenta", 7, diamond(x, y)));
  }
  d.on("plan")
    .plate("root-plate", "pad", "hull-deep", 0.5, octagon(0, 0, 0.62))
    .plate("trunk", "trunk-1", "hull", 0.6, octagon(0, 0, 0.2))
    .ring("ld-b", "core-ring", "cyan", 6.5, [-0.045, 0], 0.26, 0.19, "detail")
    .strip("ld-b", "core-node", "glow", 6.6, octagon(-0.045, 0, 0.08));
  d.write(
    {
      essence: { en: "A projected tree: a segmented navy trunk pylon with a cyan light line on a projector pad, straight branch struts, and a canopy of overlapping shards in two depths — opaque teal plates behind, translucent scan-lined hologram panes with a facet seam in front, a few only as wire outlines, all chamfered — strewn with magenta fruit diamonds and small shards that drift loose at the rim.", de: "Ein projizierter Baum: ein gegliederter marineblauer Stammpylon mit cyanfarbener Lichtlinie auf einer Projektorplatte, gerade Aststreben und eine Krone aus sich überlagernden Scherben in zwei Tiefen — hinten deckende petrolfarbene Platten, vorn durchscheinende Hologrammscheiben mit Abtastzeilen und Facettenfuge, einige nur als Drahtumriss, alle gefast —, bestreut mit magentafarbenen Fruchtrauten und kleinen Scherben, die sich am Rand lösen." },
      proportions: { en: "Height 6.40 m, crown 6.82 m by 6.17 m and trunk 0.42 m are the measured ones; the shards of each foliage bone keep the extent of its realistic lobe; each is an octagon with 45° chamfers.", de: "Höhe 6,40 m, Krone 6,82 m auf 6,17 m und Stamm 0,42 m sind die gemessenen; die Scherben jedes Laubknochens behalten die Ausdehnung seines realistischen Lappens; jede ist ein Achteck mit 45°-Fasen." },
      simplified: { en: "Lobed foliage clouds are two or three flat shards per foliage bone, the root flare is a pad and a wedge, curved branches are straight struts, apples are diamonds.", de: "Die gelappten Laubwolken sind zwei bis drei ebene Scherben je Laubknochen, der Wurzelanlauf ist Platte und Keil, gebogene Äste sind gerade Streben, Äpfel sind Rauten." },
      omitted: { en: "Bark, twigs and fruiting spurs, leaf texture, the outer scaffold branches in the front view.", de: "Borke, Zweige und Fruchtspieße, Blatttextur, die äußeren Gerüstäste in der Vorderansicht." },
    },
    { en: "Drawn by hand for the futuristic style on the rig of the asset (root plate, trunk, leaders, scaffolds, seven foliage bones).", de: "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet (Wurzelteller, Stamm, Leittriebe, Gerüstäste, sieben Laubknochen)." },
  );
}
