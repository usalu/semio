/** 🐈️ The domestic cat, modelled futuristic: a plated robot cat with a wedge head, a cyan visor, a spine light, joint pins of light and a segmented tail whose magenta tip hovers free. */
import { Model, both, box, octagon } from "./🧰️board.ts";
import type { V } from "./🧰️board.ts";

export function domesticCat(): void {
  const m = new Model("🐕️animals/domestic-cat", { "hull-deep": "short-fur", hull: "short-fur", "hull-lift": "short-fur", cyan: "cornea", magenta: "bare-skin" });
  const limb = (half: number, wide: number): V[] => box(-half, -wide, half, wide, 0.005);
  const rump: V[] = [[-0.047, -0.02], [-0.047, 0.005], [-0.021, 0.031], [0.05, 0.031], [0.05, -0.094], [0.032, -0.094]];
  const chest = both([[0.035, -0.115], [0.054, -0.09], [0.054, -0.005], [0.035, 0.023]]);
  const head: V[] = [[0.325, 0.022], [0.335, 0.07], [0.36, 0.081], [0.39, 0.07], [0.429, 0.036], [0.429, 0.014], [0.34, 0.014]];
  m.side("pelvis", "rump", "hull", rump, -0.034, 0.034)
    .side("pelvis", "rump-cheek-f", "hull", rump, 0.034, 0.048, { taper: [1, 0.75] })
    .side("pelvis", "rump-cheek-n", "hull", rump, -0.048, -0.034, { taper: [0.75, 1] })
    .block("pelvis", "spine-light-0", "cyan", [-0.03, 0.028, -0.005], [0.05, 0.036, 0.005])
    .block("lumbar", "loin-core", "hull-deep", [0.04, -0.085, -0.04], [0.19, 0.012, 0.04])
    .front("lumbar", "loin", "hull", both([[0.045, -0.102], [0.063, -0.08], [0.063, 0.005], [0.04, 0.031]]), 0.059, 0.169)
    .block("lumbar", "spine-light-1", "cyan", [0.059, 0.028, -0.005], [0.169, 0.036, 0.005])
    .block("thorax-a", "ribs-core", "hull-deep", [0.165, -0.09, -0.038], [0.28, 0.01, 0.038])
    .front("thorax-a", "ribs", "hull-lift", both([[0.04, -0.113], [0.056, -0.09], [0.056, 0], [0.036, 0.028]]), 0.178, 0.261)
    .block("thorax-a", "spine-light-2", "cyan", [0.178, 0.025, -0.005], [0.261, 0.033, 0.005])
    .block("thorax-a", "flank-light-f", "magenta", [0.19, -0.064, 0.052], [0.25, -0.048, 0.059])
    .block("thorax-a", "flank-light-n", "magenta", [0.19, -0.064, -0.059], [0.25, -0.048, -0.052])
    .front("thorax-b", "chest", "hull-lift", chest, 0.27, 0.298)
    .front("thorax-b", "chest-prow", "hull-lift", chest, 0.298, 0.319, { taper: [1, 0.6] })
    .front("thorax-b", "chest-light", "magenta", [[-0.02, -0.07], [0, -0.084], [0.02, -0.07], [0.02, -0.058], [0, -0.072], [-0.02, -0.058]], 0.31, 0.3225)
    .side("neck", "neck", "hull-deep", [[0.285, -0.045], [0.332, -0.05], [0.362, 0.008], [0.345, 0.059], [0.3, 0.04], [0.262, 0.02]], -0.031, 0.031)
    .side("jaw", "jaw", "hull-deep", [[0.34, 0.016], [0.414, 0.016], [0.414, 0.001], [0.4, -0.005], [0.345, -0.005]], -0.02, 0.02)
    .side("head", "head", "hull-lift", head, -0.016, 0.016)
    .side("head", "head-cheek-f", "hull-lift", head, 0.016, 0.041, { taper: [1, 0.45] })
    .side("head", "head-cheek-n", "hull-lift", head, -0.041, -0.016, { taper: [0.45, 1] })
    .side("head", "visor", "cyan", [[0.372, 0.043], [0.421, 0.043], [0.405, 0.063], [0.376, 0.07]], -0.024, 0.024)
    .block("head", "nose", "magenta", [0.425, 0.015, -0.006], [0.432, 0.027, 0.006])
    .front("ear-f", "ear-f", "hull", [[0.01, 0.063], [0.046, 0.063], [0.045, 0.098], [0.035, 0.119], [0.027, 0.119]], 0.342, 0.362)
    .front("ear-n", "ear-n", "hull", [[-0.01, 0.063], [-0.046, 0.063], [-0.045, 0.098], [-0.035, 0.119], [-0.027, 0.119]], 0.342, 0.362);
  const tail: readonly (readonly [number, number, number, number, string])[] = [[0.006, 0.06, 0.0145, 0.012, "hull"], [0.005, 0.06, 0.011, 0.0105, "hull-lift"], [0.005, 0.058, 0.0105, 0.0105, "hull"], [0.005, 0.053, 0.0105, 0.01, "hull-lift"], [0.013, 0.058, 0.01, 0.007, "magenta"]];
  tail.forEach(([u0, u1, r0, r1, swatch], i) => {
    m.bound(`tail-${i + 1}`, `tail-${i + 1}`, swatch, "yz", octagon(0, 0, r0), u0, u1, { role: "body", material: "short-fur", taper: [1, r1 / r0] });
    if (i < 4) m.bound(`tail-${i + 1}`, `tail-core-${i + 1}`, "hull-deep", "yz", octagon(0, 0, 0.006), -0.004, i === 3 ? 0.059 : 0.068);
  });
  for (const [side, s] of [["f", 1], ["n", -1]] as const) {
    m.side(`thigh-h${side}`, `thigh-h${side}`, "hull-lift", [[-0.036, 0.018], [0.03, 0.023], [0.066, -0.02], [0.066, -0.084], [0.046, -0.103], [0.002, -0.088], [-0.041, -0.03]], s * 0.032, s * 0.06)
      .strut(`shank-h${side}`, `shank-h${side}`, "hull", [0.047, -0.086, s * 0.0415], [-0.035, -0.15, s * 0.0415], limb(0.022, 0.0165), { taper: [1, 0.77] })
      .side(`shank-h${side}`, `hock-h${side}`, "cyan", octagon(-0.035, -0.15, 0.0095), s * 0.02, s * 0.062)
      .strut(`metatarsus-h${side}`, `metatarsus-h${side}`, "hull", [-0.035, -0.148, s * 0.035], [-0.023, -0.216, s * 0.035], limb(0.016, 0.013), { taper: [1, 0.84] })
      .side(`paw-h${side}`, `paw-h${side}`, "hull-deep", [[-0.034, -0.235], [0.013, -0.235], [0.013, -0.223], [-0.002, -0.208], [-0.034, -0.208]], s * 0.018, s * 0.05, { material: "bare-skin" })
      .side(`scapula-f${side}`, `shoulder-f${side}`, "hull-lift", [[0.232, 0.018], [0.275, 0.026], [0.308, -0.01], [0.3, -0.058], [0.25, -0.05], [0.227, -0.02]], s * 0.04, s * 0.064)
      .strut(`humerus-f${side}`, `humerus-f${side}`, "hull", [0.285, -0.04, s * 0.04], [0.216, -0.098, s * 0.04], limb(0.022, 0.014), { taper: [1, 0.82] })
      .strut(`forearm-f${side}`, `forearm-f${side}`, "hull", [0.216, -0.098, s * 0.037], [0.223, -0.184, s * 0.037], box(-0.0115, -0.014, 0.0175, 0.014, 0.005), { taper: [1, 0.83] })
      .side(`forearm-f${side}`, `elbow-f${side}`, "cyan", octagon(0.216, -0.098, 0.0095), s * 0.019, s * 0.058)
      .strut(`metacarpus-f${side}`, `metacarpus-f${side}`, "hull", [0.223, -0.18, s * 0.034], [0.23, -0.217, s * 0.034], box(-0.0095, -0.014, 0.0145, 0.014, 0.005), { taper: [1, 0.9] })
      .side(`paw-f${side}`, `paw-f${side}`, "hull-deep", [[0.222, -0.2342], [0.258, -0.2342], [0.262, -0.231], [0.262, -0.223], [0.249, -0.209], [0.219, -0.209], [0.219, -0.232]], s * 0.016, s * 0.053, { material: "bare-skin" });
  }
  m.write({
    essence: { en: "A plated robot cat: four trunk shells floating on a dark core under a cyan spine light, haunch and shoulder shields, faceted strut legs on cyan joint pins, a wedge head with tapered cheeks and a wrap-over cyan visor, plate ears, a magenta nose, chest chevron and flank lights, and a tail of five octagonal segments on a thin core whose magenta tip hovers free.", de: "Eine Plattenroboterkatze: vier Rumpfschalen, die auf einem dunklen Kern unter einem cyanfarbenen Rückenlicht schweben, Keulen- und Schulterschilde, facettierte Strebenbeine auf cyanfarbenen Gelenkbolzen, ein Keilkopf mit verjüngten Wangen und übergreifendem cyanfarbenem Visier, Plattenohren, magentafarbene Nase, Brustwinkel und Flankenlichter und ein Schwanz aus fünf achteckigen Segmenten auf dünnem Kern, dessen magentafarbene Spitze frei schwebt." },
    proportions: { en: "Length 0.76 m with tail, shoulder height 0.27 m, ear tips at 0.35 m, body width 0.13 m as drawn; all sections are chamfered rectangles or octagons with straight tapers.", de: "Länge 0,76 m mit Schwanz, Schulterhöhe 0,27 m, Ohrspitzen auf 0,35 m, Körperbreite 0,13 m wie gezeichnet; alle Querschnitte sind gefaste Rechtecke oder Achtecke mit gerader Verjüngung." },
    simplified: { en: "Every bone carries one rigid shell; the ribs are 6 mm narrower than drawn so the shoulder shields stand outside them; near and far legs share the same swatches (the darker far side of the drawing is depth, not colour).", de: "Jeder Knochen trägt eine starre Schale; die Rippen sind 6 mm schmaler als gezeichnet, damit die Schulterschilde aussen stehen; nahe und ferne Beine haben dieselben Farbflächen (die dunklere ferne Seite der Zeichnung ist Tiefe, nicht Farbe)." },
    omitted: { en: "Whiskers, toes, claws, eyes, fur.", de: "Schnurrhaare, Zehen, Krallen, Augen, Fell." },
  });
}
