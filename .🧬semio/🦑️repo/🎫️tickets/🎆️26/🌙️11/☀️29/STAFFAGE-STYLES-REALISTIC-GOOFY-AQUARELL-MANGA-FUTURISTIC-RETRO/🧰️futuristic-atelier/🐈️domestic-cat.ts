/** 🐈️ The domestic cat, hand-drawn futuristic: a plated robot cat with a wedge head, a cyan visor, a spine light, joint lights and a segmented tail whose magenta tip hovers free. */
import { Drawing, both, box, flip, mirror, sides } from "./🧰️board.ts";
import type { V } from "./🧰️board.ts";

/** 📏️ A straight tapered strut from `a` to `b` with the half widths `wa` and `wb`. */
function strut(a: V, b: V, wa: number, wb: number): V[] {
  const length = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const nx = -(b[1] - a[1]) / length, ny = (b[0] - a[0]) / length;
  return [[a[0] + nx * wa, a[1] + ny * wa], [a[0] - nx * wa, a[1] - ny * wa], [b[0] - nx * wb, b[1] - ny * wb], [b[0] + nx * wb, b[1] + ny * wb]];
}
const diamond = (x: number, y: number, r: number): V[] => [[x - r, y], [x, y - r], [x + r, y], [x, y + r]];
/** 🐾️ The five tail segments as half profiles about their bones (u along the bone, radius): revolved, so a wrapped or lashing tail reads in every view; the last one starts a gap away and hovers. */
const TAIL: readonly (readonly V[])[] = [
  [[0.006, 0], [0.006, 0.0145], [0.06, 0.012], [0.06, 0]],
  [[0.005, 0], [0.005, 0.011], [0.06, 0.0105], [0.06, 0]],
  [[0.005, 0], [0.005, 0.0105], [0.058, 0.0105], [0.058, 0]],
  [[0.005, 0], [0.005, 0.0105], [0.053, 0.01], [0.053, 0]],
  [[0.013, 0], [0.013, 0.01], [0.058, 0.007], [0.058, 0]],
];
const tail = (d: Drawing, z: number): void =>
  TAIL.forEach((profile, i) => d.solid(`tail-${i + 1}`, `tail-${i + 1}`, i === 4 ? "magenta" : i % 2 === 0 ? "hull" : "hull-lift", z + i * 0.01, profile, { kind: "revolved", axisBone: `tail-${i + 1}`, axis: "u", axisX: 0, axisZ: 0, mirror: true }));

export function domesticCat(): void {
  const d = new Drawing("🐕️animals/domestic-cat", { body: 0.08, detail: 0.07 });
  d.on("elevation");
  for (const [side, far] of [["f", true], ["n", false]] as const) {
    const z = far ? 1 : 5;
    const plate = far ? "hull-deep" : "hull", lift = far ? "hull" : "hull-lift";
    d.plate(`shank-h${side}`, `shank-h${side}`, plate, z, strut([0.047, -0.086], [-0.035, -0.15], 0.022, 0.017))
      .plate(`metatarsus-h${side}`, `metatarsus-h${side}`, plate, z + 0.1, strut([-0.035, -0.148], [-0.023, -0.216], 0.016, 0.0135))
      .plate(`paw-h${side}`, `paw-h${side}`, "hull-deep", z + 0.2, [[-0.034, -0.235], [0.013, -0.235], [0.013, -0.223], [-0.002, -0.208], [-0.034, -0.208]])
      .plate(`thigh-h${side}`, `thigh-h${side}`, lift, z + 0.3, [[-0.036, 0.018], [0.03, 0.023], [0.066, -0.02], [0.066, -0.084], [0.046, -0.103], [0.002, -0.088], [-0.041, -0.03]])
      .disc(`shank-h${side}`, `hock-h${side}`, "cyan", z + 0.4, [-0.035, -0.15], 0.0095)
      .plate(`humerus-f${side}`, `humerus-f${side}`, plate, z, strut([0.285, -0.04], [0.216, -0.098], 0.022, 0.018))
      .plate(`forearm-f${side}`, `forearm-f${side}`, plate, z + 0.1, [[0.2334, -0.0965], [0.2045, -0.099], [0.214, -0.1848], [0.2379, -0.1827]])
      .plate(`metacarpus-f${side}`, `metacarpus-f${side}`, plate, z + 0.15, [[0.2373, -0.1775], [0.2136, -0.1816], [0.2218, -0.2184], [0.2431, -0.2147]])
      .plate(`paw-f${side}`, `paw-f${side}`, "hull-deep", z + 0.2, [[0.222, -0.2342], [0.258, -0.2342], [0.262, -0.231], [0.262, -0.223], [0.249, -0.209], [0.219, -0.209], [0.219, -0.232]])
      .plate(`scapula-f${side}`, `shoulder-f${side}`, lift, z + 0.3, [[0.232, 0.018], [0.275, 0.026], [0.308, -0.01], [0.3, -0.058], [0.25, -0.05], [0.227, -0.02]])
      .disc(`forearm-f${side}`, `elbow-f${side}`, "cyan", z + 0.4, [0.216, -0.098], 0.0095);
  }
  d.plate("neck", "neck", "hull-deep", 2.5, [[0.285, -0.045], [0.332, -0.05], [0.362, 0.008], [0.345, 0.059], [0.3, 0.04], [0.262, 0.02]])
    .plate("pelvis", "rump", "hull", 3, [[-0.047, -0.02], [-0.047, 0.005], [-0.021, 0.031], [0.05, 0.031], [0.05, -0.094], [0.032, -0.094]])
    .plate("lumbar", "loin", "hull", 3, [[0.059, 0.031], [0.169, 0.031], [0.169, -0.108], [0.059, -0.096]])
    .plate("thorax-a", "ribs", "hull-lift", 3, [[0.178, 0.03], [0.261, 0.027], [0.261, -0.117], [0.178, -0.11]])
    .plate("thorax-b", "chest", "hull-lift", 3, [[0.27, 0.026], [0.298, 0.021], [0.319, 0], [0.319, -0.086], [0.29, -0.115], [0.27, -0.115]])
    .seam("pelvis", "spine-light-0", "cyan", 3.2, [[-0.03, 0.014], [0.05, 0.014]])
    .seam("lumbar", "spine-light-1", "cyan", 3.2, [[0.059, 0.014], [0.169, 0.014]])
    .seam("thorax-a", "spine-light-2", "cyan", 3.2, [[0.178, 0.013], [0.261, 0.011]])
    .strip("thorax-a", "flank-light", "magenta", 3.3, box(0.19, -0.064, 0.25, -0.048))
    .plate("ear-f", "ear-f", "hull-deep", 3.6, [[0.34, 0.063], [0.365, 0.068], [0.364, 0.105], [0.354, 0.119], [0.347, 0.119]])
    .plate("jaw", "jaw", "hull-deep", 3.8, [[0.34, 0.012], [0.414, 0.012], [0.414, 0.001], [0.4, -0.005], [0.345, -0.005]])
    .plate("head", "head", "hull-lift", 4, [[0.325, 0.022], [0.335, 0.07], [0.36, 0.081], [0.39, 0.07], [0.429, 0.036], [0.429, 0.014], [0.34, 0.014]])
    .strip("head", "visor", "cyan", 4.2, [[0.366, 0.04], [0.416, 0.04], [0.401, 0.058], [0.373, 0.065]])
    .plate("ear-n", "ear-n", "hull", 4.4, [[0.338, 0.063], [0.363, 0.068], [0.362, 0.105], [0.352, 0.119], [0.345, 0.119]]);
  tail(d, 2);

  d.on("front");
  tail(d, 0.2);
  const each = (name: string, bone: string, swatch: string, z: number, points: readonly V[]) => {
    d.plate(`${bone}f`, `${name}f`, swatch, z, points);
    d.plate(`${bone}n`, `${name}n`, swatch, z, mirror(points));
  };
  each("thigh-h", "thigh-h", "hull", 1, box(0.01, -0.1, 0.058, 0.02, 0.012));
  each("shank-h", "shank-h", "hull-deep", 1.05, box(0.025, -0.158, 0.058, -0.07, 0.008));
  each("metatarsus-h", "metatarsus-h", "hull-deep", 1.1, box(0.022, -0.224, 0.048, -0.135, 0.006));
  each("paw-h", "paw-h", "hull-deep", 1.15, box(0.018, -0.235, 0.05, -0.208, [0, 0, 0.008, 0.008]));
  d.plate("pelvis", "rump", "hull", 2, both([[0.035, -0.094], [0.048, -0.07], [0.048, 0.01], [0.03, 0.031]]))
    .plate("lumbar", "loin", "hull", 2.2, both([[0.045, -0.11], [0.063, -0.085], [0.063, 0.005], [0.04, 0.032]]))
    .plate("thorax-a", "ribs", "hull-lift", 2.4, both([[0.045, -0.117], [0.062, -0.09], [0.062, 0], [0.04, 0.027]]))
    .plate("thorax-b", "chest", "hull-lift", 2.6, both([[0.035, -0.115], [0.054, -0.09], [0.054, -0.005], [0.035, 0.023]]))
    .strip("thorax-b", "chest-light", "magenta", 2.8, [[-0.02, -0.082], [0, -0.096], [0.02, -0.082], [0.02, -0.07], [0, -0.084], [-0.02, -0.07]]);
  each("shoulder-f", "scapula-f", "hull-lift", 3, box(0.02, -0.056, 0.052, 0.022, 0.01));
  each("humerus-f", "humerus-f", "hull", 3.1, box(0.026, -0.106, 0.054, -0.03, 0.007));
  each("forearm-f", "forearm-f", "hull", 3.2, box(0.023, -0.19, 0.051, -0.09, 0.006));
  each("metacarpus-f", "metacarpus-f", "hull", 3.3, box(0.02, -0.226, 0.048, -0.175, 0.005));
  each("paw-f", "paw-f", "hull-deep", 3.4, box(0.016, -0.235, 0.053, -0.209, [0, 0, 0.009, 0.009]));
  d.plate("neck", "neck", "hull-deep", 4, both([[0.03, -0.06], [0.037, -0.02], [0.03, 0.05]]))
    .plate("jaw", "jaw", "hull-deep", 4.8, both([[0.016, -0.005], [0.023, 0.004], [0.02, 0.014]]));
  d.plate("ear-f", "ear-f", "hull", 4.5, [[0.01, 0.063], [0.046, 0.063], [0.045, 0.098], [0.035, 0.119], [0.027, 0.119]])
    .plate("ear-n", "ear-n", "hull", 4.5, mirror([[0.01, 0.063], [0.046, 0.063], [0.045, 0.098], [0.035, 0.119], [0.027, 0.119]]))
    .plate("head", "head", "hull-lift", 5, both([[0.02, 0.006], [0.041, 0.024], [0.041, 0.06], [0.028, 0.081]]))
    .strip("head", "visor", "cyan", 5.2, both([[0, 0.034], [0.037, 0.046], [0.037, 0.06], [0.022, 0.067]]))
    .strip("head", "nose", "magenta", 5.3, diamond(0, 0.019, 0.007));

  d.on("plan");
  const pair = (name: string, bone: string, swatch: string, z: number, points: readonly V[]) => {
    d.plate(`${bone}f`, `${name}f`, swatch, z, points);
    d.plate(`${bone}n`, `${name}n`, swatch, z, flip(points));
  };
  pair("paw-h", "paw-h", "hull-deep", 0.5, box(-0.034, 0.018, 0.013, 0.05, 0.008));
  pair("metatarsus-h", "metatarsus-h", "hull-deep", 0.6, box(-0.052, 0.022, -0.012, 0.048, 0.006));
  pair("shank-h", "shank-h", "hull-deep", 0.7, box(-0.05, 0.025, 0.065, 0.058, 0.008));
  pair("thigh-h", "thigh-h", "hull", 0.8, box(-0.041, 0.01, 0.066, 0.058, 0.012));
  pair("paw-f", "paw-f", "hull-deep", 0.5, box(0.219, 0.016, 0.262, 0.053, 0.009));
  pair("metacarpus-f", "metacarpus-f", "hull", 0.6, box(0.208, 0.02, 0.241, 0.048, 0.005));
  pair("forearm-f", "forearm-f", "hull", 0.7, box(0.2, 0.023, 0.236, 0.051, 0.006));
  pair("humerus-f", "humerus-f", "hull", 0.8, box(0.204, 0.026, 0.298, 0.054, 0.007));
  pair("shoulder-f", "scapula-f", "hull-lift", 0.9, box(0.227, 0.02, 0.308, 0.052, 0.01));
  tail(d, 1.5);
  d.plate("jaw", "jaw", "hull-deep", 1.8, sides([[0.414, 0.01], [0.4, 0.023], [0.345, 0.023]]))
    .plate("neck", "neck", "hull-deep", 1.9, sides([[0.356, 0.03], [0.266, 0.037]]))
    .plate("pelvis", "rump", "hull", 2, sides([[0.05, 0.048], [-0.02, 0.048], [-0.047, 0.024]]))
    .plate("lumbar", "loin", "hull", 2, sides([[0.169, 0.063], [0.059, 0.056]]))
    .plate("thorax-a", "ribs", "hull-lift", 2, sides([[0.261, 0.058], [0.178, 0.062]]))
    .plate("thorax-b", "chest", "hull-lift", 2, sides([[0.319, 0.03], [0.298, 0.054], [0.27, 0.054]]))
    .seam("pelvis", "spine-light-0", "cyan", 2.2, [[-0.03, 0], [0.05, 0]])
    .seam("lumbar", "spine-light-1", "cyan", 2.2, [[0.059, 0], [0.169, 0]])
    .seam("thorax-a", "spine-light-2", "cyan", 2.2, [[0.178, 0], [0.261, 0]])
    .strip("thorax-a", "flank-light", "magenta", 2.3, box(0.19, -0.03, 0.25, -0.014))
    .plate("head", "head", "hull-lift", 3, sides([[0.429, 0.012], [0.4, 0.036], [0.36, 0.041], [0.328, 0.03]]))
    .strip("head", "visor", "cyan", 3.2, [[0.416, -0.02], [0.416, 0.02], [0.4, 0.036], [0.384, 0.036], [0.394, 0.017], [0.394, -0.017], [0.384, -0.036], [0.4, -0.036]])
    .plate("ear-f", "ear-f", "hull", 3.4, box(0.338, 0.01, 0.363, 0.046, 0.006))
    .plate("ear-n", "ear-n", "hull", 3.4, flip(box(0.338, 0.01, 0.363, 0.046, 0.006)));
  d.write(
    {
      essence: { en: "A plated robot cat: rump, loin, ribs and chest as four plates with open seams under a cyan spine light, haunch and shoulder shields over strut legs with cyan joint lights, a wedge head whose eyes are one cyan visor, chamfered ears, and a tail of five tapering segments whose magenta tip hovers clear of the rest.", de: "Eine gepanzerte Roboterkatze: Kruppe, Lende, Rippen und Brust als vier Platten mit offenen Fugen unter einem cyanfarbenen Rückenlicht, Keulen- und Schulterschilde über Strebenbeinen mit cyanfarbenen Gelenklichtern, ein Keilkopf, dessen Augen ein cyanfarbenes Visier sind, gefaste Ohren und ein Schwanz aus fünf sich verjüngenden Gliedern, dessen magentafarbene Spitze frei schwebt." },
      proportions: { en: "Length 0.76 m, shoulder height 0.26 m, ear tips at 0.354 m and the joint positions of all four legs are the measured ones; the trunk plates keep the tucked belly and the level back, every limb is a straight strut between its joints.", de: "Länge 0,76 m, Schulterhöhe 0,26 m, Ohrspitzen auf 0,354 m und die Gelenklagen aller vier Beine sind die gemessenen; die Rumpfplatten behalten den aufgezogenen Bauch und den geraden Rücken, jedes Glied ist eine gerade Strebe zwischen seinen Gelenken." },
      simplified: { en: "Muscle masses are flat shields and struts, the muzzle and the jowls one wedge with a thin jaw plate, the eyes one visor, each paw one chamfered block.", de: "Muskelmassen sind ebene Schilde und Streben, Schnauze und Backen ein Keil mit dünner Kieferplatte, die Augen ein Visier, jede Pfote ein gefaster Block." },
      omitted: { en: "Fur and tabby stripes, whiskers, toes and pads, inner ear, brow and mouth line.", de: "Fell und Tabbystreifen, Schnurrhaare, Zehen und Ballen, Innenohr, Braue und Maullinie." },
    },
    { en: "Drawn by hand for the futuristic style on the rig of the asset; every trunk, tail, ear, jaw and leg bone carries its own plate so walking, stalking, sitting and stretching move on the same joints.", de: "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet; jeder Rumpf-, Schwanz-, Ohr-, Kiefer- und Beinknochen trägt seine eigene Platte, sodass Gehen, Schleichen, Sitzen und Strecken um dieselben Gelenke bewegen." },
  );
}
