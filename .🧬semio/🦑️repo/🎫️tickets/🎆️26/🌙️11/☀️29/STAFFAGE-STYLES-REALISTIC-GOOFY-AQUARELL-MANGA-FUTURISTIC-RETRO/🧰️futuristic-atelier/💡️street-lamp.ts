/** 💡️ The street lamp, hand-drawn futuristic: a segmented light pylon on a chamfered plinth, a 45° gusset, and a light blade that hovers clear of the arm. */
import { Drawing, both, box, octagon } from "./🧰️board.ts";
import type { V } from "./🧰️board.ts";

export function streetLamp(): void {
  const d = new Drawing("🪑️objects/street-lamp");
  const segments: readonly (readonly [number, number, number, number])[] = [[1.03, 2.5, 0.06, 0.055], [2.54, 4.0, 0.055, 0.05], [4.04, 5.5, 0.05, 0.045]];
  const cap: V[] = [[-0.05, 5.54], [0.05, 5.54], [0.09, 5.58], [0.09, 5.92], [0.05, 5.96], [-0.05, 5.96], [-0.09, 5.92], [-0.09, 5.58]];
  const beacon: V[] = [[-0.025, 5.96], [0.025, 5.96], [0.025, 5.985], [0.01, 6], [-0.01, 6], [-0.025, 5.985]];
  for (const view of ["elevation", "front"] as const) {
    d.on(view)
      .plate("foundation", "plinth", "hull-deep", 1, both([[0.25, 0], [0.25, 0.09], [0.19, 0.15]]))
      .strip("foundation", "plinth-light", "cyan", 1.2, box(-0.19, 0.036, 0.19, 0.062))
      .plate("pole", "sleeve", "hull", 2, both([[0.11, 0.15], [0.11, 0.95], [0.065, 0.995]]))
      .strip("pole", "sleeve-band", "magenta", 2.2, box(-0.065, 0.5, 0.065, 0.535))
      .seam("pole", "sleeve-seam", "cyan", 2.3, [[-0.11, 0.78], [0.11, 0.78]])
      .plate("pole", "core", "hull-deep", 2.5, box(-0.022, 0.995, 0.022, 5.56));
    segments.forEach(([y0, y1, w0, w1], i) => {
      d.plate("pole", `shaft-${i}`, "hull-lift", 3, [[-w0, y0], [w0, y0], [w1, y1], [-w1, y1]]);
      d.strip("pole", `shaft-light-${i}`, "cyan", 3.5, box(-0.012, y0 + 0.14, 0.012, y1 - 0.14));
    });
    d.plate("pole", "cap", "hull-deep", 4, cap).strip("pole", "beacon", "magenta", 4.2, beacon);
  }
  d.on("elevation")
    .plate("arm", "gusset", "hull", 3.8, [[0.09, 5.37], [0.49, 5.77], [0.37, 5.77], [0.09, 5.49]])
    .plate("arm", "beam", "hull-lift", 3.9, [[0.09, 5.77], [0.66, 5.77], [0.695, 5.805], [0.66, 5.84], [0.09, 5.84]])
    .seam("arm", "beam-seam", "cyan", 4.1, [[0.14, 5.805], [0.62, 5.805]])
    .plate("head", "blade", "hull-deep", 5, [[0.74, 5.775], [0.76, 5.755], [1.19, 5.755], [1.225, 5.79], [1.225, 5.805], [1.03, 5.863], [0.79, 5.863], [0.74, 5.813]])
    .strip("head", "emitter", "glow", 5.2, box(0.8, 5.745, 1.17, 5.767))
    .seam("head", "blade-fin", "magenta", 5.3, [[0.81, 5.835], [1.04, 5.835]]);
  d.on("front")
    .plate("arm", "gusset", "hull", 4.5, box(-0.02, 5.37, 0.02, 5.77))
    .plate("arm", "beam", "hull-lift", 4.6, box(-0.035, 5.77, 0.035, 5.84, 0.012))
    .plate("head", "blade", "hull-deep", 5, both([[0.11, 5.755], [0.137, 5.782], [0.137, 5.82], [0.094, 5.863]]))
    .strip("head", "emitter", "glow", 5.2, box(-0.09, 5.745, 0.09, 5.767))
    .seam("head", "blade-fin", "magenta", 5.3, [[-0.075, 5.818], [0.075, 5.818]]);
  const ringLine = box(-0.19, -0.19, 0.19, 0.19, 0.05);
  d.on("plan")
    .plate("foundation", "plinth", "hull-deep", 1, box(-0.25, -0.25, 0.25, 0.25, 0.07))
    .seam("foundation", "plinth-light", "cyan", 1.2, [...ringLine, ringLine[0]!])
    .plate("pole", "sleeve", "hull", 2, octagon(0, 0, 0.11))
    .plate("arm", "beam", "hull-lift", 3, [[0.09, -0.035], [0.66, -0.035], [0.695, 0], [0.66, 0.035], [0.09, 0.035]])
    .seam("arm", "beam-seam", "cyan", 3.2, [[0.14, 0], [0.62, 0]])
    .plate("pole", "cap", "hull-deep", 4, octagon(0, 0, 0.09))
    .strip("pole", "beacon", "magenta", 4.2, octagon(0, 0, 0.028))
    .plate("head", "blade", "hull-deep", 5, [[0.74, -0.09], [0.787, -0.137], [1.14, -0.137], [1.225, -0.052], [1.225, 0.052], [1.14, 0.137], [0.787, 0.137], [0.74, 0.09]])
    .seam("head", "blade-seam-r", "cyan", 5.1, [[0.8, -0.09], [1.13, -0.09]])
    .seam("head", "blade-seam-l", "cyan", 5.1, [[0.8, 0.09], [1.13, 0.09]])
    .strip("head", "blade-fin", "magenta", 5.3, box(0.83, -0.013, 1.06, 0.013));
  d.write(
    {
      essence: { en: "A light pylon instead of a lamp post: a chamfered plinth with a cyan service strip, a navy sleeve, three shaft plates floating on a dark core with a cyan light line, a 45° gusset, and a light blade that hovers a hand's width clear of the arm with a white-hot emitter below and a magenta fin above.", de: "Ein Lichtpylon statt eines Lampenmasts: gefaster Sockel mit cyanfarbenem Wartungsstreifen, marineblaue Manschette, drei Schaftplatten, die auf einem dunklen Kern schweben, mit cyanfarbener Lichtlinie, eine 45°-Knagge und eine Lichtklinge, die eine Handbreit frei vor dem Ausleger schwebt, unten weiß glühender Strahler, oben magentafarbene Finne." },
      proportions: { en: "Height 6.00 m, reach 1.225 m, plinth 0.50 m and blade width 0.274 m are the measured ones; every corner is a 45° chamfer, the shaft tapers in three straight steps from 120 to 90 mm.", de: "Höhe 6,00 m, Ausladung 1,225 m, Sockel 0,50 m und Klingenbreite 0,274 m sind die gemessenen; jede Ecke ist eine 45°-Fase, der Schaft verjüngt sich in drei geraden Stufen von 120 auf 90 mm." },
      simplified: { en: "The conical pole became three plates with open seams of 40 mm, the round brace a flat gusset, the luminaire housing one wedge, the lens a single emitter strip.", de: "Der konische Mast wurde zu drei Platten mit 40 mm offenen Fugen, die runde Strebe zu einer ebenen Knagge, das Leuchtengehäuse zu einem Keil, die Linse zu einem einzigen Strahlerstreifen." },
      omitted: { en: "Anchor nuts, base cover curve, cooling fins and the pole highlight.", de: "Ankermuttern, Rundung der Fußabdeckung, Kühlrippen und das Glanzlicht des Masts." },
    },
    { en: "Drawn by hand for the futuristic style on the rig of the asset (foundation, pole, arm, head).", de: "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet (Fundament, Mast, Ausleger, Kopf)." },
  );
}
