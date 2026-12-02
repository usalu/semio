/** 🐈️ The domestic cat, futuristic, at 1:100 and 1:200: the plated robot cat of the approval set, generalised by hand per scale (panel, module). There is no 1:500: the realistic cat is unavailable there (below the printable feature size), so the style is too.
 * @see ../🎚️futuristic-scale-rules.md
 */
import { Drawing, Model, both, box, flip, mirror, octagon, sides } from "./🧰️board.ts";
import type { Scale, V } from "./🧰️board.ts";

const FOLDER = "🐕️animals/domestic-cat";
const MATERIALS = { "hull-deep": "short-fur", hull: "short-fur", "hull-lift": "short-fur", cyan: "cornea", magenta: "bare-skin" };
const SKIN = { material: "bare-skin" };
const SIDES = [["f", 1], ["n", -1]] as const;

/** 📏️ A straight tapered strut from `a` to `b` with the half widths `wa` and `wb`. */
function strut(a: V, b: V, wa: number, wb: number): V[] {
  const length = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const nx = -(b[1] - a[1]) / length, ny = (b[0] - a[0]) / length;
  const r = (n: number) => Math.round(n * 10000) / 10000;
  return [[r(a[0] + nx * wa), r(a[1] + ny * wa)], [r(a[0] - nx * wa), r(a[1] - ny * wa)], [r(b[0] - nx * wb), r(b[1] - ny * wb)], [r(b[0] + nx * wb), r(b[1] + ny * wb)]];
}
type Segment = readonly [from: number, to: number, r0: number, r1: number, swatch: string];
const tail2d = (d: Drawing, z: number, segments: readonly Segment[]): void =>
  segments.forEach(([u0, u1, r0, r1, swatch], i) => d.solid(`tail-${i + 1}`, `tail-${i + 1}`, swatch, z + i * 0.01, [[u0, 0], [u0, r0], [u1, r1], [u1, 0]], { kind: "revolved", axisBone: `tail-${i + 1}`, axis: "u", axisX: 0, axisZ: 0, mirror: true }));
const tail3d = (m: Model, segments: readonly Segment[], role: "body" | undefined = "body"): void =>
  segments.forEach(([u0, u1, r0, r1, swatch], i) => void m.bound(`tail-${i + 1}`, `tail-${i + 1}`, swatch, "yz", octagon(0, 0, r0), u0, u1, { role, material: "short-fur", taper: [1, r1 / r0] }));
type Each = (name: string, bone: string, swatch: string, z: number, points: readonly V[]) => void;
const pairs = (d: Drawing, turn: (points: readonly V[]) => V[]): Each => (name, bone, swatch, z, points) => {
  d.plate(`${bone}f`, `${name}f`, swatch, z, points);
  d.plate(`${bone}n`, `${name}n`, swatch, z, turn(points));
};

const NECK: V[] = [[0.285, -0.045], [0.332, -0.05], [0.362, 0.008], [0.345, 0.059], [0.3, 0.04], [0.262, 0.02]];
const HEAD: V[] = [[0.325, 0.022], [0.335, 0.07], [0.36, 0.081], [0.39, 0.07], [0.429, 0.036], [0.429, 0.014], [0.34, 0.014]];
const THIGH: V[] = [[-0.036, 0.018], [0.03, 0.023], [0.066, -0.02], [0.066, -0.084], [0.046, -0.103], [0.002, -0.088], [-0.041, -0.03]];
const RUMP: V[] = [[-0.047, -0.02], [-0.047, 0.005], [-0.021, 0.031], [0.05, 0.031], [0.05, -0.094], [0.032, -0.094]];
const SHOULDER: V[] = [[0.232, 0.018], [0.275, 0.026], [0.308, -0.01], [0.3, -0.058], [0.25, -0.05], [0.227, -0.02]];
const PAW_H: V[] = [[-0.034, -0.235], [0.013, -0.235], [0.013, -0.223], [-0.002, -0.208], [-0.034, -0.208]];
const PAW_F: V[] = [[0.222, -0.2342], [0.262, -0.2342], [0.262, -0.223], [0.249, -0.209], [0.219, -0.209], [0.219, -0.232]];
const FOREARM: V[] = [[0.2334, -0.0965], [0.2045, -0.099], [0.214, -0.1848], [0.2379, -0.1827]];
const METACARPUS: V[] = [[0.2373, -0.1775], [0.2123, -0.1816], [0.2208, -0.2184], [0.2431, -0.2147]];

function panel(): void {
  const TAIL: readonly Segment[] = [[0.006, 0.06, 0.0145, 0.0125, "hull"], [0.005, 0.06, 0.0125, 0.0125, "hull-lift"], [0.005, 0.058, 0.0125, 0.0125, "hull"], [0.005, 0.053, 0.0125, 0.0125, "hull-lift"], [0.03, 0.058, 0.0125, 0.009, "magenta"]];
  const d = new Drawing(FOLDER, 100, { body: 0.07, detail: 0.06 });
  d.on("elevation");
  for (const [side, far] of [["f", true], ["n", false]] as const) {
    const z = far ? 1 : 5;
    const plate = far ? "hull-deep" : "hull", lift = far ? "hull" : "hull-lift";
    d.plate(`shank-h${side}`, `shank-h${side}`, plate, z, strut([0.047, -0.086], [-0.035, -0.15], 0.022, 0.017))
      .plate(`metatarsus-h${side}`, `metatarsus-h${side}`, plate, z + 0.1, strut([-0.035, -0.148], [-0.023, -0.216], 0.016, 0.0135))
      .plate(`paw-h${side}`, `paw-h${side}`, "hull-deep", z + 0.2, PAW_H)
      .plate(`thigh-h${side}`, `thigh-h${side}`, lift, z + 0.3, THIGH)
      .plate(`humerus-f${side}`, `humerus-f${side}`, plate, z, strut([0.285, -0.04], [0.216, -0.098], 0.022, 0.018))
      .plate(`forearm-f${side}`, `forearm-f${side}`, plate, z + 0.1, FOREARM)
      .plate(`metacarpus-f${side}`, `metacarpus-f${side}`, plate, z + 0.15, METACARPUS)
      .plate(`paw-f${side}`, `paw-f${side}`, "hull-deep", z + 0.2, PAW_F)
      .plate(`scapula-f${side}`, `shoulder-f${side}`, lift, z + 0.3, SHOULDER);
  }
  d.plate("neck", "neck", "hull-deep", 2.5, NECK)
    .plate("pelvis", "rump", "hull", 3, RUMP)
    .plate("lumbar", "loin", "hull", 3, [[0.059, 0.031], [0.169, 0.031], [0.169, -0.108], [0.059, -0.096]])
    .plate("thorax-a", "chest", "hull-lift", 3, [[0.178, 0.03], [0.298, 0.021], [0.319, 0], [0.319, -0.086], [0.29, -0.115], [0.178, -0.11]])
    .seam("lumbar", "spine-light-0", "cyan", 3.2, [[-0.025, 0.014], [0.169, 0.014]])
    .seam("thorax-a", "spine-light-1", "cyan", 3.2, [[0.178, 0.013], [0.3, 0.008]])
    .strip("thorax-a", "flank-light", "magenta", 3.3, box(0.19, -0.066, 0.25, -0.046))
    .plate("ear-f", "ear-f", "hull-deep", 3.6, [[0.34, 0.063], [0.365, 0.068], [0.364, 0.105], [0.354, 0.119], [0.347, 0.119]])
    .plate("jaw", "jaw", "hull-deep", 3.8, [[0.34, 0.012], [0.414, 0.012], [0.414, 0.001], [0.4, -0.005], [0.345, -0.005]])
    .plate("head", "head", "hull-lift", 4, HEAD)
    .strip("head", "visor", "cyan", 4.2, [[0.366, 0.04], [0.416, 0.04], [0.401, 0.058], [0.373, 0.065]])
    .plate("ear-n", "ear-n", "hull", 4.4, [[0.338, 0.063], [0.363, 0.068], [0.362, 0.105], [0.352, 0.119], [0.345, 0.119]]);
  tail2d(d, 2, TAIL);

  d.on("front");
  tail2d(d, 0.2, TAIL);
  const each = pairs(d, mirror);
  each("thigh-h", "thigh-h", "hull", 1, box(0.01, -0.1, 0.058, 0.02, 0.012));
  each("shank-h", "shank-h", "hull-deep", 1.05, box(0.025, -0.158, 0.058, -0.07));
  each("metatarsus-h", "metatarsus-h", "hull-deep", 1.1, box(0.022, -0.224, 0.048, -0.135));
  each("paw-h", "paw-h", "hull-deep", 1.15, box(0.018, -0.235, 0.05, -0.208));
  d.plate("pelvis", "rump", "hull", 2, both([[0.035, -0.094], [0.048, -0.07], [0.048, 0.01], [0.03, 0.031]]))
    .plate("lumbar", "loin", "hull", 2.2, both([[0.045, -0.11], [0.063, -0.085], [0.063, 0.005], [0.04, 0.032]]))
    .plate("thorax-a", "chest", "hull-lift", 2.4, both([[0.04, -0.115], [0.06, -0.09], [0.06, 0], [0.038, 0.028]]));
  each("shoulder-f", "scapula-f", "hull-lift", 3, box(0.02, -0.056, 0.052, 0.022, 0.01));
  each("humerus-f", "humerus-f", "hull", 3.1, box(0.026, -0.106, 0.054, -0.03));
  each("forearm-f", "forearm-f", "hull", 3.2, box(0.023, -0.19, 0.051, -0.09));
  each("metacarpus-f", "metacarpus-f", "hull", 3.3, box(0.02, -0.226, 0.048, -0.175));
  each("paw-f", "paw-f", "hull-deep", 3.4, box(0.016, -0.235, 0.053, -0.209));
  const ear: V[] = [[0.01, 0.063], [0.046, 0.063], [0.045, 0.098], [0.035, 0.119], [0.027, 0.119]];
  d.plate("neck", "neck", "hull-deep", 4, both([[0.03, -0.06], [0.037, -0.02], [0.03, 0.05]]))
    .plate("jaw", "jaw", "hull-deep", 4.8, both([[0.016, -0.005], [0.023, 0.004], [0.02, 0.014]]))
    .plate("ear-f", "ear-f", "hull", 4.5, ear)
    .plate("ear-n", "ear-n", "hull", 4.5, mirror(ear))
    .plate("head", "head", "hull-lift", 5, both([[0.02, 0.006], [0.041, 0.024], [0.041, 0.06], [0.028, 0.081]]))
    .strip("head", "visor", "cyan", 5.2, both([[0, 0.034], [0.037, 0.046], [0.037, 0.06], [0.022, 0.067]]));

  d.on("plan");
  const pair = pairs(d, flip);
  pair("paw-h", "paw-h", "hull-deep", 0.5, box(-0.034, 0.018, 0.013, 0.05));
  pair("metatarsus-h", "metatarsus-h", "hull-deep", 0.6, box(-0.052, 0.022, -0.012, 0.048));
  pair("shank-h", "shank-h", "hull-deep", 0.7, box(-0.05, 0.025, 0.065, 0.058));
  pair("thigh-h", "thigh-h", "hull", 0.8, box(-0.041, 0.01, 0.066, 0.058, 0.012));
  pair("paw-f", "paw-f", "hull-deep", 0.5, box(0.219, 0.016, 0.262, 0.053));
  pair("metacarpus-f", "metacarpus-f", "hull", 0.6, box(0.208, 0.02, 0.241, 0.048));
  pair("forearm-f", "forearm-f", "hull", 0.7, box(0.2, 0.023, 0.236, 0.051));
  pair("humerus-f", "humerus-f", "hull", 0.8, box(0.204, 0.026, 0.298, 0.054));
  pair("shoulder-f", "scapula-f", "hull-lift", 0.9, box(0.227, 0.02, 0.308, 0.052, 0.01));
  tail2d(d, 1.5, TAIL);
  d.plate("jaw", "jaw", "hull-deep", 1.8, sides([[0.414, 0.01], [0.4, 0.023], [0.345, 0.023]]))
    .plate("neck", "neck", "hull-deep", 1.9, sides([[0.356, 0.03], [0.266, 0.037]]))
    .plate("pelvis", "rump", "hull", 2, sides([[0.05, 0.048], [-0.02, 0.048], [-0.047, 0.024]]))
    .plate("lumbar", "loin", "hull", 2, sides([[0.169, 0.063], [0.059, 0.056]]))
    .plate("thorax-a", "chest", "hull-lift", 2, sides([[0.319, 0.03], [0.298, 0.054], [0.178, 0.06]]))
    .seam("lumbar", "spine-light-0", "cyan", 2.2, [[-0.025, 0], [0.169, 0]])
    .seam("thorax-a", "spine-light-1", "cyan", 2.2, [[0.178, 0], [0.3, 0]])
    .strip("thorax-a", "flank-light", "magenta", 2.3, box(0.19, -0.034, 0.25, -0.014))
    .plate("head", "head", "hull-lift", 3, sides([[0.429, 0.012], [0.4, 0.036], [0.36, 0.041], [0.328, 0.03]]))
    .strip("head", "visor", "cyan", 3.2, [[0.416, -0.02], [0.416, 0.02], [0.4, 0.036], [0.38, 0.036], [0.392, 0.017], [0.392, -0.017], [0.38, -0.036], [0.4, -0.036]])
    .plate("ear-f", "ear-f", "hull", 3.4, box(0.338, 0.01, 0.363, 0.046))
    .plate("ear-n", "ear-n", "hull", 3.4, flip(box(0.338, 0.01, 0.363, 0.046)));
  d.write({
    essence: { en: "The robot cat at panel level: rump, loin and one chest shell under a cyan spine light, haunch and shoulder shields, strut legs on their own bones, a wedge head with a cyan visor, plate ears, a magenta flank light, and a tail of four segments whose magenta tip hovers 36 mm free.", de: "Die Roboterkatze auf Paneelebene: Kruppe, Lende und eine Brustschale unter einem cyanfarbenen Rückenlicht, Keulen- und Schulterschilde, Strebenbeine auf ihren eigenen Knochen, ein Keilkopf mit cyanfarbenem Visier, Plattenohren, ein magentafarbenes Flankenlicht und ein Schwanz aus vier Segmenten, dessen magentafarbene Spitze 36 mm frei schwebt." },
    proportions: { en: "0.76 m long, 0.354 m tall, 0.126 m wide as measured; struts 27–44 mm, tail 25–29 mm (0.25–0.3 mm on paper).", de: "0,76 m lang, 0,354 m hoch, 0,126 m breit wie gemessen; Streben 27–44 mm, Schwanz 25–29 mm (0,25–0,3 mm auf dem Papier)." },
    simplified: { en: "Ribs and chest are one shell; the spine light is two lines; small chamfers of the legs are square; the tail is a little thicker so it prints.", de: "Rippen und Brust sind eine Schale; das Rückenlicht besteht aus zwei Linien; kleine Fasen der Beine sind rechtwinklig; der Schwanz ist etwas dicker, damit er druckt." },
    omitted: { en: "Joint lights at hock and elbow, magenta nose and chest chevron.", de: "Gelenklichter an Sprunggelenk und Ellbogen, magentafarbene Nase und Brustwinkel." },
  });

  const m = new Model(FOLDER, 100, MATERIALS);
  const limb = (half: number, wide: number): V[] => box(-half, -wide, half, wide, 0.005);
  const chest = both([[0.04, -0.115], [0.06, -0.09], [0.06, 0], [0.038, 0.028]]);
  m.side("pelvis", "rump", "hull", RUMP, -0.034, 0.034)
    .side("pelvis", "rump-cheek-f", "hull", RUMP, 0.034, 0.048, { taper: [1, 0.75] })
    .side("pelvis", "rump-cheek-n", "hull", RUMP, -0.048, -0.034, { taper: [0.75, 1] })
    .front("lumbar", "loin", "hull", both([[0.045, -0.102], [0.063, -0.08], [0.063, 0.005], [0.04, 0.031]]), 0.045, 0.172)
    .block("lumbar", "spine-light-0", "cyan", [-0.025, 0.026, -0.0075], [0.169, 0.038, 0.0075])
    .front("thorax-a", "chest", "hull-lift", chest, 0.17, 0.298)
    .front("thorax-a", "chest-prow", "hull-lift", chest, 0.298, 0.319, { taper: [1, 0.6] })
    .block("thorax-a", "spine-light-1", "cyan", [0.178, 0.022, -0.0075], [0.3, 0.034, 0.0075])
    .block("thorax-a", "flank-light-f", "magenta", [0.19, -0.066, 0.054], [0.25, -0.046, 0.064])
    .block("thorax-a", "flank-light-n", "magenta", [0.19, -0.066, -0.064], [0.25, -0.046, -0.054])
    .side("neck", "neck", "hull-deep", NECK, -0.031, 0.031)
    .side("jaw", "jaw", "hull-deep", [[0.34, 0.016], [0.414, 0.016], [0.414, 0.001], [0.4, -0.005], [0.345, -0.005]], -0.02, 0.02)
    .side("head", "head", "hull-lift", HEAD, -0.016, 0.016)
    .side("head", "head-cheek-f", "hull-lift", HEAD, 0.016, 0.041, { taper: [1, 0.45] })
    .side("head", "head-cheek-n", "hull-lift", HEAD, -0.041, -0.016, { taper: [0.45, 1] })
    .side("head", "visor", "cyan", [[0.372, 0.043], [0.421, 0.043], [0.405, 0.063], [0.376, 0.07]], -0.024, 0.024)
    .front("ear-f", "ear-f", "hull", [[0.01, 0.063], [0.046, 0.063], [0.045, 0.098], [0.035, 0.119], [0.027, 0.119]], 0.342, 0.362)
    .front("ear-n", "ear-n", "hull", [[-0.01, 0.063], [-0.046, 0.063], [-0.045, 0.098], [-0.035, 0.119], [-0.027, 0.119]], 0.342, 0.362);
  tail3d(m, TAIL);
  for (const [side, s] of SIDES) {
    m.side(`thigh-h${side}`, `thigh-h${side}`, "hull-lift", THIGH, s * 0.032, s * 0.06)
      .strut(`shank-h${side}`, `shank-h${side}`, "hull", [0.047, -0.086, s * 0.0415], [-0.035, -0.15, s * 0.0415], limb(0.022, 0.0165), { taper: [1, 0.77] })
      .strut(`metatarsus-h${side}`, `metatarsus-h${side}`, "hull", [-0.035, -0.148, s * 0.035], [-0.023, -0.216, s * 0.035], limb(0.016, 0.013), { taper: [1, 0.84] })
      .side(`paw-h${side}`, `paw-h${side}`, "hull-deep", PAW_H, s * 0.018, s * 0.05, SKIN)
      .side(`scapula-f${side}`, `shoulder-f${side}`, "hull-lift", SHOULDER, s * 0.04, s * 0.064)
      .strut(`humerus-f${side}`, `humerus-f${side}`, "hull", [0.285, -0.04, s * 0.04], [0.216, -0.098, s * 0.04], limb(0.022, 0.014), { taper: [1, 0.82] })
      .strut(`forearm-f${side}`, `forearm-f${side}`, "hull", [0.216, -0.098, s * 0.037], [0.223, -0.184, s * 0.037], box(-0.0115, -0.014, 0.0175, 0.014, 0.005), { taper: [1, 0.83] })
      .strut(`metacarpus-f${side}`, `metacarpus-f${side}`, "hull", [0.223, -0.18, s * 0.034], [0.23, -0.217, s * 0.034], box(-0.0105, -0.014, 0.0145, 0.014, 0.005), { taper: [1, 0.9] })
      .side(`paw-f${side}`, `paw-f${side}`, "hull-deep", [[0.222, -0.2342], [0.258, -0.2342], [0.262, -0.231], [0.262, -0.223], [0.249, -0.209], [0.219, -0.209], [0.219, -0.232]], s * 0.016, s * 0.053, SKIN);
  }
  m.write({
    essence: { en: "The robot cat in 42 plates: a rump with tapered cheeks, a loin shell and one chest shell with a prow under two cyan spine lights, magenta flank lights, haunch and shoulder shields, faceted strut legs, a wedge head with tapered cheeks and a cyan visor, plate ears, and four octagonal tail segments before a hovering magenta tip.", de: "Die Roboterkatze in 42 Platten: eine Kruppe mit verjüngten Wangen, eine Lendenschale und eine Brustschale mit Bug unter zwei cyanfarbenen Rückenlichtern, magentafarbene Flankenlichter, Keulen- und Schulterschilde, facettierte Strebenbeine, ein Keilkopf mit verjüngten Wangen und cyanfarbenem Visier, Plattenohren und vier achteckige Schwanzsegmente vor einer schwebenden magentafarbenen Spitze." },
    proportions: { en: "As drawn at 1:100: 0.76 m long, 0.354 m tall, 0.126 m wide.", de: "Wie bei 1:100 gezeichnet: 0,76 m lang, 0,354 m hoch, 0,126 m breit." },
    simplified: { en: "The trunk shells have no dark core and close on one another; the tail segments sit directly on their bones without a core.", de: "Die Rumpfschalen haben keinen dunklen Kern und schließen aneinander; die Schwanzsegmente sitzen ohne Kern direkt auf ihren Knochen." },
    omitted: { en: "Joint pins, nose, chest chevron, trunk and tail cores.", de: "Gelenkbolzen, Nase, Brustwinkel, Rumpf- und Schwanzkerne." },
  });
}

function module(): void {
  const TAIL: readonly Segment[] = [[0.004, 0.064, 0.015, 0.015, "hull"], [0, 0.064, 0.015, 0.015, "hull"], [0, 0.063, 0.015, 0.015, "hull"], [0, 0.036, 0.015, 0.015, "hull"], [0.02, 0.058, 0.015, 0.01, "magenta"]];
  const HIND: V[] = [[-0.047, -0.02], [-0.047, 0.005], [-0.021, 0.031], [0.2, 0.031], [0.2, -0.11], [0.05, -0.096], [0.032, -0.094]];
  const CHEST: V[] = [[0.19, 0.03], [0.298, 0.021], [0.319, 0], [0.319, -0.086], [0.29, -0.115], [0.19, -0.112]];
  const JAW: V[] = [[0.34, 0.016], [0.414, 0.016], [0.405, -0.006], [0.345, -0.006]];
  const VISOR: V[] = [[0.362, 0.036], [0.424, 0.036], [0.402, 0.064], [0.368, 0.07]];
  const SHANK = strut([0.047, -0.086], [-0.035, -0.15], 0.025, 0.025);
  const FOOT_H: V[] = [[-0.048, -0.142], [0.002, -0.142], [0.008, -0.21], [0.013, -0.222], [0.013, -0.235], [-0.04, -0.235]];
  const UPPER_F: V[] = [[0.232, 0.018], [0.275, 0.026], [0.308, -0.01], [0.3, -0.058], [0.236, -0.116], [0.198, -0.084], [0.227, -0.02]];
  const LOWER_F: V[] = [[0.194, -0.09], [0.244, -0.09], [0.25, -0.186], [0.2, -0.186]];
  const FOOT_F: V[] = [[0.2, -0.176], [0.25, -0.176], [0.262, -0.215], [0.262, -0.235], [0.212, -0.235]];
  const EAR: V[] = [[0.01, 0.063], [0.046, 0.063], [0.045, 0.098], [0.03, 0.119]];
  const d = new Drawing(FOLDER, 200, { body: 0.06, detail: 0.05 });
  d.on("elevation");
  for (const [side, far] of [["f", true], ["n", false]] as const) {
    const z = far ? 1 : 5;
    const plate = far ? "hull-deep" : "hull";
    d.plate(`shank-h${side}`, `shank-h${side}`, plate, z, SHANK)
      .plate(`metatarsus-h${side}`, `foot-h${side}`, plate, z + 0.1, FOOT_H)
      .plate(`thigh-h${side}`, `thigh-h${side}`, plate, z + 0.3, THIGH)
      .plate(`forearm-f${side}`, `forearm-f${side}`, plate, z + 0.1, LOWER_F)
      .plate(`metacarpus-f${side}`, `foot-f${side}`, plate, z + 0.15, FOOT_F)
      .plate(`humerus-f${side}`, `upper-f${side}`, plate, z + 0.3, UPPER_F);
  }
  d.plate("neck", "neck", "hull-deep", 2.5, NECK)
    .plate("lumbar", "hindbody", "hull", 3, HIND)
    .plate("thorax-b", "chest", "hull", 3, CHEST)
    .strip("lumbar", "spine-light-0", "cyan", 3.2, box(-0.02, 0.02, 0.2, 0.045))
    .strip("thorax-b", "spine-light-1", "cyan", 3.2, box(0.19, 0.012, 0.3, 0.04))
    .plate("ear-f", "ear-f", "hull-deep", 3.6, [[0.34, 0.063], [0.365, 0.068], [0.364, 0.105], [0.352, 0.119]])
    .plate("jaw", "jaw", "hull-deep", 3.8, JAW)
    .plate("head", "head", "hull-lift", 4, HEAD)
    .strip("head", "visor", "cyan", 4.2, VISOR)
    .plate("ear-n", "ear-n", "hull", 4.4, [[0.338, 0.063], [0.363, 0.068], [0.362, 0.105], [0.35, 0.119]]);
  tail2d(d, 2, TAIL);

  d.on("front");
  tail2d(d, 0.2, TAIL);
  const each = pairs(d, mirror);
  each("thigh-h", "thigh-h", "hull", 1, box(0.016, -0.103, 0.058, 0.023));
  each("shank-h", "shank-h", "hull", 1.05, box(0.02, -0.17, 0.058, -0.066));
  each("foot-h", "metatarsus-h", "hull", 1.1, box(0.02, -0.235, 0.05, -0.142));
  d.plate("lumbar", "hindbody", "hull", 2, box(-0.06, -0.11, 0.06, 0.031))
    .strip("lumbar", "spine-light-0", "cyan", 2.1, box(-0.015, 0.02, 0.015, 0.045))
    .plate("thorax-b", "chest", "hull", 2.4, box(-0.06, -0.115, 0.06, 0.03))
    .strip("thorax-b", "spine-light-1", "cyan", 2.5, box(-0.015, 0.012, 0.015, 0.04));
  each("upper-f", "humerus-f", "hull", 3, box(0.012, -0.116, 0.055, 0.026));
  each("forearm-f", "forearm-f", "hull", 3.2, box(0.022, -0.186, 0.055, -0.09));
  each("foot-f", "metacarpus-f", "hull", 3.3, box(0.02, -0.235, 0.05, -0.176));
  d.plate("neck", "neck", "hull-deep", 4, box(-0.033, -0.05, 0.033, 0.059))
    .plate("jaw", "jaw", "hull-deep", 4.8, box(-0.02, -0.006, 0.02, 0.016))
    .plate("ear-f", "ear-f", "hull", 4.5, EAR)
    .plate("ear-n", "ear-n", "hull", 4.5, mirror(EAR))
    .plate("head", "head", "hull-lift", 5, box(-0.041, 0.014, 0.041, 0.081))
    .strip("head", "visor", "cyan", 5.2, box(-0.043, 0.036, 0.043, 0.07));

  d.on("plan");
  const pair = pairs(d, flip);
  pair("foot-h", "metatarsus-h", "hull", 0.6, box(-0.048, 0.02, 0.013, 0.05));
  pair("shank-h", "shank-h", "hull", 0.7, box(-0.05, 0.02, 0.062, 0.058));
  pair("thigh-h", "thigh-h", "hull", 0.8, box(-0.041, 0.016, 0.066, 0.058));
  pair("foot-f", "metacarpus-f", "hull", 0.6, box(0.2, 0.02, 0.262, 0.05));
  pair("forearm-f", "forearm-f", "hull", 0.7, box(0.194, 0.022, 0.25, 0.055));
  pair("upper-f", "humerus-f", "hull", 0.8, box(0.198, 0.012, 0.308, 0.055));
  tail2d(d, 1.5, TAIL);
  d.plate("jaw", "jaw", "hull-deep", 1.8, box(0.34, -0.02, 0.414, 0.02))
    .plate("neck", "neck", "hull-deep", 1.9, box(0.262, -0.033, 0.362, 0.033))
    .plate("lumbar", "hindbody", "hull", 2, box(-0.047, -0.06, 0.2, 0.06))
    .plate("thorax-b", "chest", "hull", 2, box(0.19, -0.06, 0.319, 0.06))
    .strip("lumbar", "spine-light-0", "cyan", 2.2, box(-0.02, -0.015, 0.2, 0.015))
    .strip("thorax-b", "spine-light-1", "cyan", 2.2, box(0.19, -0.015, 0.3, 0.015))
    .plate("head", "head", "hull-lift", 3, box(0.325, -0.041, 0.429, 0.041))
    .strip("head", "visor", "cyan", 3.2, box(0.362, -0.043, 0.424, 0.043))
    .plate("ear-f", "ear-f", "hull", 3.4, box(0.338, 0.01, 0.364, 0.046))
    .plate("ear-n", "ear-n", "hull", 3.4, flip(box(0.338, 0.01, 0.364, 0.046)));
  d.write({
    essence: { en: "The robot cat at module level: a hindbody and a chest shell under a cyan spine ridge, three plates a leg, a wedge head crossed by a cyan visor band, pointed plate ears, and a strut tail whose magenta tip still hovers.", de: "Die Roboterkatze auf Modulebene: eine Hinterleib- und eine Brustschale unter einem cyanfarbenen Rückengrat, je Bein drei Platten, ein Keilkopf mit querlaufendem cyanfarbenem Visierband, spitze Plattenohren und ein Strebenschwanz, dessen magentafarbene Spitze weiterhin schwebt." },
    proportions: { en: "0.76 m long, 0.354 m tall, 0.12 m wide; legs 50 mm and tail 30 mm thick (0.25 and 0.15 mm on paper; a thicker tail would dip below the ground when wrapped), spine ridge 25 mm, visor 30 mm.", de: "0,76 m lang, 0,354 m hoch, 0,12 m breit; Beine 50 mm und Schwanz 30 mm stark (0,25 und 0,15 mm auf dem Papier; ein dickerer Schwanz tauchte eingerollt unter den Boden), Rückengrat 25 mm, Visier 30 mm." },
    simplified: { en: "Rump and loin are one shell on the loin, ribs and chest one on the chest; shield and upper leg are one plate; paws merge into the foot plates; trunk and head are chamfered in the side view only; two navy steps, the head alone is raised.", de: "Kruppe und Lende sind eine Schale auf der Lende, Rippen und Brust eine auf der Brust; Schild und Oberschenkel sind eine Platte; Pfoten gehen in den Fußplatten auf; Rumpf und Kopf sind nur in der Seitenansicht gefast; zwei Marinestufen, allein der Kopf ist erhaben." },
    omitted: { en: "Flank light, joint lights, nose, chest chevron, paws as parts of their own.", de: "Flankenlicht, Gelenklichter, Nase, Brustwinkel, Pfoten als eigene Teile." },
  });

  const m = new Model(FOLDER, 200, MATERIALS);
  m.side("lumbar", "hindbody", "hull", HIND, -0.06, 0.06)
    .block("lumbar", "spine-light-0", "cyan", [-0.02, 0.02, -0.015], [0.2, 0.045, 0.015])
    .side("thorax-b", "chest", "hull", CHEST, -0.06, 0.06)
    .block("thorax-b", "spine-light-1", "cyan", [0.19, 0.012, -0.015], [0.3, 0.04, 0.015])
    .side("neck", "neck", "hull-deep", NECK, -0.033, 0.033)
    .side("jaw", "jaw", "hull-deep", JAW, -0.02, 0.02)
    .side("head", "head", "hull-lift", HEAD, -0.041, 0.041)
    .side("head", "visor", "cyan", VISOR, -0.043, 0.043)
    .front("ear-f", "ear-f", "hull", EAR, 0.338, 0.364)
    .front("ear-n", "ear-n", "hull", mirror(EAR), 0.338, 0.364);
  tail3d(m, TAIL);
  for (const [side, s] of SIDES) {
    m.side(`thigh-h${side}`, `thigh-h${side}`, "hull", THIGH, s * 0.016, s * 0.058)
      .side(`shank-h${side}`, `shank-h${side}`, "hull", SHANK, s * 0.02, s * 0.058)
      .side(`metatarsus-h${side}`, `foot-h${side}`, "hull", FOOT_H, s * 0.02, s * 0.05)
      .side(`humerus-f${side}`, `upper-f${side}`, "hull", UPPER_F, s * 0.012, s * 0.055)
      .side(`forearm-f${side}`, `forearm-f${side}`, "hull", LOWER_F, s * 0.022, s * 0.055)
      .side(`metacarpus-f${side}`, `foot-f${side}`, "hull", FOOT_F, s * 0.02, s * 0.05);
  }
  m.write({
    essence: { en: "The robot cat in 27 plates: hindbody and chest shells with a cyan spine ridge, three plates a leg, neck, jaw, a wedge head with a cyan visor band, plate ears and an octagonal strut tail with a hovering magenta tip.", de: "Die Roboterkatze in 27 Platten: Hinterleib- und Brustschale mit cyanfarbenem Rückengrat, je Bein drei Platten, Hals, Kiefer, ein Keilkopf mit cyanfarbenem Visierband, Plattenohren und ein achteckiger Strebenschwanz mit schwebender magentafarbener Spitze." },
    proportions: { en: "As drawn at 1:200: 0.76 m long, 0.354 m tall, 0.12 m wide.", de: "Wie bei 1:200 gezeichnet: 0,76 m lang, 0,354 m hoch, 0,12 m breit." },
    simplified: { en: "Every part is cut in the side view and pushed across; the spine ridge stands 14 mm above the back; one solid per bone the realistic 1:200 cat uses.", de: "Jedes Teil ist in der Seitenansicht geschnitten und quer geschoben; das Rückengrat steht 14 mm über dem Rücken; je Knochen, den die realistische Katze bei 1:200 nutzt, ein Körper." },
    omitted: { en: "Flank lights, shields, paws, cheeks of head and rump.", de: "Flankenlichter, Schilde, Pfoten, Wangen von Kopf und Kruppe." },
  });
}

/** 🐈️ Writes the scales asked for; 1:500 does not exist for the cat. */
export function domesticCat(scales: readonly Scale[]): void {
  if (scales.includes(100)) panel();
  if (scales.includes(200)) module();
}
