/** 🪑️ The café chair, modelled futuristic: strut plates, a chamfered seat slab on a magenta edge light, a split back shield with lit seams and hovering light bars for stretchers. */
import { Model, box } from "./🧰️board.ts";
import type { V } from "./🧰️board.ts";

export function cafeChair(): void {
  const m = new Model("🛋️furniture/cafe-chair", { "hull-deep": "steel-tube", hull: "steel-tube", "hull-lift": "beech-timber", cyan: "polyamide-glide", magenta: "polyamide-glide" });
  const seat: V[] = [[0.03, -0.185], [0.06, -0.215], [0.425, -0.215], [0.475, -0.165], [0.475, 0.165], [0.425, 0.215], [0.06, 0.215], [0.03, 0.185]];
  const rim: V[] = [[0.024, -0.187], [0.058, -0.221], [0.427, -0.221], [0.481, -0.167], [0.481, 0.167], [0.427, 0.221], [0.058, 0.221], [0.024, 0.187]];
  for (const [side, s] of [["l", 1], ["r", -1]] as const) {
    m.side("leg-rear", `leg-rear-${side}`, "hull", [[-0.013, 0], [0.037, 0], [0.0958, 0.42], [0.0458, 0.42]], s * 0.172, s * 0.212)
      .strut("leg-front", `leg-front-${side}`, "hull", [0.443, 0.0015, s * 0.202], [0.4265, 0.42, s * 0.1835], box(-0.025, -0.021, 0.025, 0.021, 0.008))
      .block("stretcher", `light-bar-${side}`, "cyan", [0.105, 0.139, s * 0.185], [0.375, 0.161, s * 0.207])
      .side("back", `back-post-${side}`, "hull-deep", [[0.046, 0.425], [0.078, 0.429], [0.018, 0.875], [-0.012, 0.872]], s * 0.175, s * 0.207);
  }
  m.plan("seat", "seat-pan", "hull-lift", seat, 0.4, 0.435, { taper: [0.84, 1] })
    .plan("seat", "seat-light", "magenta", rim, 0.425, 0.441)
    .plan("seat", "seat", "hull-lift", seat, 0.437, 0.461)
    .plan("seat", "seat-seam", "cyan", box(0.094, -0.156, 0.406, 0.156, 0.042), 0.459, 0.464)
    .plan("seat", "seat-pad", "hull", box(0.1, -0.15, 0.4, 0.15, 0.04), 0.46, 0.467, { material: "beech-timber" })
    .bound("back", "back-lower", "hull", "zx", box(-0.175, 0.109, 0.175, 0.203, 0.02), -0.032, -0.004, { material: "beech-timber" })
    .bound("back", "back-glow", "cyan", "zx", box(-0.168, 0.256, 0.168, 0.31), -0.024, -0.012)
    .bound("back", "back-upper-sill", "hull", "zx", [[-0.175, 0.2494], [0.175, 0.2494], [0.175, 0.294], [0.142, 0.294], [0.112, 0.2636], [-0.112, 0.2636], [-0.142, 0.294], [-0.175, 0.294]], -0.032, -0.004, { material: "beech-timber" })
    .bound("back", "back-upper", "hull", "zx", [[-0.175, 0.302], [-0.138, 0.302], [-0.108, 0.2716], [0.108, 0.2716], [0.138, 0.302], [0.175, 0.302], [0.175, 0.383], [0.125, 0.433], [-0.125, 0.433], [-0.175, 0.383]], -0.032, -0.004, { material: "beech-timber" })
    .bound("back", "back-light", "cyan", "zx", box(-0.11, 0.3585, 0.11, 0.3767), -0.036, 0);
  m.write({
    essence: { en: "A chair of plates: four navy strut legs, a chamfered seat slab that sits on a magenta edge light over a faceted pan, an inset seat pad framed by a cyan seam, dark back posts carrying a split shield whose seam and slot glow cyan, and two cyan light bars that hover where the stretchers were.", de: "Ein Stuhl aus Platten: vier marineblaue Strebenbeine, eine gefaste Sitzplatte auf einem magentafarbenen Kantenlicht über einer facettierten Wanne, ein eingelassenes Sitzpolster mit cyanfarbener Fuge, dunkle Lehnenpfosten mit geteiltem Schild, dessen Fuge und Schlitz cyan leuchten, und zwei cyanfarbene Lichtbalken, die an Stelle der Stege schweben." },
    proportions: { en: "Height 0.875 m, seat 0.445 × 0.43 m at 0.46 m, leg plates 50 × 40 mm and the shield 0.35 m wide as drawn; all corners are 45° chamfers.", de: "Höhe 0,875 m, Sitz 0,445 × 0,43 m auf 0,46 m, Beinplatten 50 × 40 mm und Schild 0,35 m breit wie gezeichnet; alle Ecken sind 45°-Fasen." },
    simplified: { en: "The seat top is level instead of sloped by 2°; the bent back boards are flat plates in the plane of the back; the light bars hover free of the legs as in the drawing.", de: "Die Sitzoberseite ist waagrecht statt um 2° geneigt; die gebogenen Lehnenbretter sind ebene Platten in der Lehnenebene; die Lichtbalken schweben wie in der Zeichnung frei zwischen den Beinen." },
    omitted: { en: "Seat rails, rivets, bolts, glides and post caps.", de: "Sitzzargen, Nieten, Schrauben, Gleiter und Pfostenkappen." },
  });
}
