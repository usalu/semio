/** 💡️ The street lamp, modelled futuristic: a segmented light pylon on a chamfered plinth, a 45° gusset, and a light blade that hovers clear of the arm. */
import { Model, box, octagon } from "./🧰️board.ts";

export function streetLamp(): void {
  const m = new Model("🪑️objects/street-lamp", { "hull-deep": "galv-steel", hull: "galv-steel", "hull-lift": "aluminium-anodised", cyan: "polycarbonate", magenta: "polycarbonate", glow: "polycarbonate" });
  m.plan("foundation", "plinth", "hull-deep", box(-0.25, -0.25, 0.25, 0.25, 0.07), 0, 0.09, { material: "concrete" })
    .plan("foundation", "plinth-shoulder", "hull-deep", box(-0.25, -0.25, 0.25, 0.25, 0.07), 0.09, 0.15, { material: "concrete", taper: [1, 0.76] })
    .plan("foundation", "plinth-light", "cyan", box(-0.254, -0.254, 0.254, 0.254, 0.072), 0.036, 0.062)
    .plan("pole", "sleeve-foot", "hull", octagon(0, 0, 0.11), 0.15, 0.5)
    .plan("pole", "sleeve-band", "magenta", octagon(0, 0, 0.114), 0.5, 0.535)
    .plan("pole", "sleeve", "hull", octagon(0, 0, 0.11), 0.535, 0.77)
    .plan("pole", "sleeve-seam", "cyan", octagon(0, 0, 0.098), 0.76, 0.8)
    .plan("pole", "sleeve-collar", "hull", octagon(0, 0, 0.11), 0.79, 0.95)
    .plan("pole", "sleeve-shoulder", "hull", octagon(0, 0, 0.11), 0.95, 0.995, { taper: [1, 0.59] })
    .plan("pole", "core", "hull-deep", octagon(0, 0, 0.03), 0.99, 5.56);
  const shafts: readonly (readonly [number, number, number, number])[] = [[1.03, 2.5, 0.06, 0.055], [2.54, 4.0, 0.055, 0.05], [4.04, 5.5, 0.05, 0.045]];
  shafts.forEach(([y0, y1, w0, w1], i) => {
    const at = (y: number) => w0 + ((w1 - w0) * (y - y0)) / (y1 - y0) + 0.004;
    const a = at(y0 + 0.14), b = at(y1 - 0.14);
    m.plan("pole", `shaft-${i}`, "hull-lift", octagon(0, 0, w0), y0, y1, { taper: [1, w1 / w0] })
      .plan("pole", `shaft-light-${i}-ahead`, "cyan", box(-a, -0.012, a, 0.012), y0 + 0.14, y1 - 0.14, { taper: [1, b / a] })
      .plan("pole", `shaft-light-${i}-across`, "cyan", box(-0.012, -a, 0.012, a), y0 + 0.14, y1 - 0.14, { taper: [1, b / a] });
  });
  m.plan("pole", "cap-neck", "hull-deep", octagon(0, 0, 0.09), 5.54, 5.58, { taper: [0.556, 1] })
    .plan("pole", "cap", "hull-deep", octagon(0, 0, 0.09), 5.58, 5.92)
    .plan("pole", "cap-seam", "cyan", octagon(0, 0, 0.093), 5.74, 5.755)
    .plan("pole", "cap-crown", "hull-deep", octagon(0, 0, 0.09), 5.92, 5.96, { taper: [1, 0.556] })
    .plan("pole", "beacon", "magenta", octagon(0, 0, 0.025), 5.955, 5.985)
    .plan("pole", "beacon-tip", "magenta", octagon(0, 0, 0.025), 5.985, 6, { taper: [1, 0.4] })
    .side("arm", "gusset", "hull", [[0.08, 5.37], [0.49, 5.77], [0.37, 5.77], [0.08, 5.49]], -0.02, 0.02)
    .front("arm", "beam", "hull-lift", box(-0.035, 5.77, 0.035, 5.84, 0.012), 0.08, 0.66)
    .front("arm", "beam-nose", "hull-lift", box(-0.035, 5.77, 0.035, 5.84, 0.012), 0.66, 0.695, { taper: [1, 0.15] })
    .block("arm", "beam-seam", "cyan", [0.14, 5.798, -0.038], [0.62, 5.812, 0.038])
    .plan("head", "blade", "hull-deep", [[0.74, -0.09], [0.787, -0.137], [1.14, -0.137], [1.225, -0.052], [1.225, 0.052], [1.14, 0.137], [0.787, 0.137], [0.74, 0.09]], 5.755, 5.805, { material: "aluminium-anodised" })
    .side("head", "blade-crest", "hull", [[0.74, 5.8], [1.225, 5.8], [1.03, 5.863], [0.79, 5.863], [0.74, 5.813]], -0.094, 0.094, { material: "aluminium-anodised" })
    .block("head", "emitter", "glow", [0.8, 5.745, -0.09], [1.17, 5.757, 0.09])
    .block("head", "blade-seam-l", "cyan", [0.8, 5.803, 0.092], [1.13, 5.811, 0.1])
    .block("head", "blade-seam-r", "cyan", [0.8, 5.803, -0.1], [1.13, 5.811, -0.092])
    .side("head", "blade-fin", "magenta", [[0.83, 5.86], [1.04, 5.86], [1.0, 5.878], [0.85, 5.878]], -0.013, 0.013);
  m.write({
    essence: { en: "A light pylon built from hard plates: an octagonal plinth with a glowing cyan service band, a navy sleeve split by a lit seam, three tapered octagonal shaft plates that float on a dark core with cyan light lines on four faces, a faceted cap with a magenta beacon, a 45° gusset under a chamfered beam, and a light blade that hovers clear of the beam with a white emitter below and a magenta fin on top.", de: "Ein Lichtpylon aus harten Platten: achteckiger Sockel mit leuchtendem cyanfarbenem Wartungsband, marineblaue Manschette mit beleuchteter Fuge, drei verjüngte achteckige Schaftplatten, die auf einem dunklen Kern schweben, mit cyanfarbenen Lichtlinien auf vier Seiten, eine facettierte Kappe mit magentafarbenem Leuchtfeuer, eine 45°-Knagge unter einem gefasten Balken und eine Lichtklinge, die frei vor dem Balken schwebt, unten der weiße Strahler, oben eine magentafarbene Finne." },
    proportions: { en: "Height 6.00 m, reach 1.225 m, plinth 0.50 m and blade width 0.274 m as drawn; every round section of the drawing is an octagon, every taper a straight facet.", de: "Höhe 6,00 m, Ausladung 1,225 m, Sockel 0,50 m und Klingenbreite 0,274 m wie gezeichnet; jeder runde Querschnitt der Zeichnung ist ein Achteck, jede Verjüngung eine gerade Facette." },
    simplified: { en: "The blade is a chamfered slab with a stepped crest instead of a sloped wedge across; the seams of the sleeve and the cap are lit rings between the plates; the shaft lights stand 4 mm proud of the plates.", de: "Die Klinge ist eine gefaste Platte mit gestuftem Kamm statt eines quer geneigten Keils; die Fugen von Manschette und Kappe sind Leuchtringe zwischen den Platten; die Schaftlichter stehen 4 mm vor den Platten." },
    omitted: { en: "Anchor nuts, base cover curve, cooling fins, latch and lens detail.", de: "Ankermuttern, Rundung der Fußabdeckung, Kühlrippen, Verschluss und Linsendetail." },
  });
}
