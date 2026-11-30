/** 🚗️ The city car, modelled futuristic: a faceted wedge pod of stepped hull panels with lit seams, one visor canopy, wrap-around light bars and light-ring wheels. */
import { Model, both, box } from "./🧰️board.ts";
import type { V } from "./🧰️board.ts";

export function cityCar(): void {
  const m = new Model("🚜️vehicles/city-car", { "hull-deep": "plastic-trim", hull: "paint", "hull-lift": "paint", visor: "glass", cyan: "glass", magenta: "glass", glow: "glass" });
  const across = (points: readonly V[], s: number): V[] => points.map(([x, z]) => [x, s * z] as V);
  m.side("chassis", "tub", "hull", [[-1.72, 0.25], [1.55, 0.25], [1.55, 0.845], [0.95, 0.958], [0.9, 0.98], [-1.72, 0.98]], -0.62, 0.62)
    .plan("chassis", "nose-chin", "hull", [[1.5, -0.8], [1.82, -0.8], [1.965, -0.5], [1.965, 0.5], [1.82, 0.8], [1.5, 0.8]], 0.25, 0.355, { taper: [0.9, 1] })
    .plan("chassis", "nose", "hull", [[1.55, -0.84], [1.82, -0.8], [1.965, -0.5], [1.965, 0.5], [1.82, 0.8], [1.55, 0.84]], 0.355, 0.62)
    .side("chassis", "nose-deck", "hull", [[1.5, 0.61], [1.965, 0.61], [1.862, 0.788], [1.5, 0.855]], -0.5, 0.5)
    .front("chassis", "intake", "hull-deep", both([[0.5, 0.3], [0.56, 0.36], [0.56, 0.47], [0.5, 0.53]]), 1.8, 1.969)
    .block("chassis", "intake-light", "magenta", [1.96, 0.4, -0.3], [1.975, 0.428, 0.3])
    .block("chassis", "light-bar", "cyan", [1.96, 0.603, -0.37], [1.97, 0.617, 0.37])
    .plan("chassis", "tail-chin", "hull", [[-1.68, -0.8], [-1.72, -0.84], [-1.964, -0.6], [-1.964, 0.6], [-1.72, 0.84], [-1.68, 0.8]], 0.25, 0.36, { taper: [0.9, 1] })
    .plan("chassis", "tail", "hull", [[-1.7, -0.84], [-1.72, -0.84], [-1.964, -0.6], [-1.964, 0.6], [-1.72, 0.84], [-1.7, 0.84]], 0.36, 0.75)
    .side("chassis", "tail-deck", "hull", [[-1.7, 0.74], [-1.964, 0.74], [-1.94, 0.815], [-1.8, 0.815], [-1.745, 0.98], [-1.7, 0.98]], -0.6, 0.6)
    .plan("chassis", "tail-light", "magenta", [[-1.78, 0.787], [-1.97, 0.602], [-1.97, -0.602], [-1.78, -0.787], [-1.76, -0.77], [-1.95, -0.59], [-1.95, 0.59], [-1.76, 0.77]], 0.62, 0.67)
    .side("chassis", "cabin-rear", "hull-deep", [[-1.3, 0.97], [-1.75, 0.97], [-1.4, 1.4], [-1.3, 1.4]], -0.58, 0.58)
    .front("chassis", "canopy", "visor", both([[0.78, 0.98], [0.6, 1.44]]), -1.33, 0.3)
    .side("chassis", "windscreen", "visor", [[0.28, 0.97], [0.93, 0.97], [0.33, 1.425], [0.28, 1.425]], -0.6, 0.6)
    .plan("chassis", "roof-rail", "hull-lift", box(-1.47, -0.61, 0.32, 0.61, 0.06), 1.42, 1.46)
    .plan("chassis", "roof", "hull-lift", box(-1.4, -0.54, 0.2, 0.54, 0.06), 1.45, 1.494)
    .block("chassis", "roof-light", "cyan", [-1.2, 1.488, -0.02], [0.04, 1.5, 0.02])
    .bound("bonnet", "bonnet", "hull-lift", "zx", [[-0.7, 0], [0.7, 0], [0.7, 0.8], [0.52, 0.945], [-0.52, 0.945], [-0.7, 0.8]], -0.06, 0.012)
    .bound("bonnet", "bonnet-seam", "cyan", "zx", box(-0.008, 0.04, 0.008, 0.9), 0.006, 0.017)
    .side("hatch", "hatch", "hull-lift", [[-1.5, 1.44], [-1.935, 0.835], [-1.75, 0.835], [-1.345, 1.4]], -0.6, 0.6)
    .side("hatch", "hatch-glass", "visor", [[-1.5855, 1.3346], [-1.8301, 0.9946], [-1.8076, 0.978], [-1.563, 1.318]], -0.48, 0.48);
  for (const [side, s] of [["l", 1], ["r", -1]] as const) {
    m.side("chassis", `flank-${side}`, "hull", [[-1.72, 0.47], [-1.5, 0.67], [-1.1, 0.67], [-0.9, 0.47], [-0.9, 0.42], [0.75, 0.42], [0.75, 0.47], [0.95, 0.67], [1.35, 0.67], [1.55, 0.47], [1.55, 0.845], [0.95, 0.958], [0.9, 0.98], [-1.72, 0.98]], s * 0.6, s * 0.78)
      .side("chassis", `quarter-${side}`, "hull-lift", [[-1.72, 0.47], [-1.5, 0.67], [-1.1, 0.67], [-0.9, 0.47], [-0.9, 0.42], [-0.407, 0.42], [-0.407, 0.93], [-1.72, 0.93]], s * 0.76, s * 0.84)
      .side("chassis", `door-${side}`, "hull-lift", [[-0.393, 0.42], [0.647, 0.42], [0.553, 0.514], [0.553, 0.93], [-0.393, 0.93]], s * 0.76, s * 0.84)
      .side("chassis", `wing-${side}`, "hull-lift", [[0.567, 0.52], [0.667, 0.42], [0.75, 0.42], [0.75, 0.47], [0.95, 0.67], [1.35, 0.67], [1.55, 0.47], [1.55, 0.845], [1.1, 0.93], [0.567, 0.93]], s * 0.76, s * 0.84)
      .block("chassis", `door-seam-rear-${side}`, "cyan", [-0.409, 0.44, s * 0.79], [-0.391, 0.93, s * 0.834])
      .block("chassis", `door-seam-front-${side}`, "cyan", [0.551, 0.52, s * 0.79], [0.569, 0.93, s * 0.834])
      .block("chassis", `belt-light-${side}`, "cyan", [-1.66, 0.93, s * 0.775], [0.9, 0.962, s * 0.846])
      .block("chassis", `flank-line-${side}`, "magenta", [-0.82, 0.588, s * 0.835], [0.36, 0.612, s * 0.848])
      .side("chassis", `flank-kick-${side}`, "magenta", [[0.36, 0.588], [0.384, 0.588], [0.492, 0.72], [0.468, 0.72]], s * 0.835, s * 0.848)
      .side("chassis", `sill-${side}`, "hull-deep", [[-0.86, 0.25], [0.71, 0.25], [0.71, 0.36], [0.65, 0.42], [-0.8, 0.42], [-0.86, 0.36]], s * 0.6, s * 0.8)
      .block("chassis", `under-glow-${side}`, "cyan", [-0.78, 0.275, s * 0.795], [0.63, 0.305, s * 0.808])
      .side("chassis", `nose-shoulder-${side}`, "hull", [[1.5, 0.61], [1.82, 0.61], [1.82, 0.7], [1.5, 0.84]], s * 0.48, s * 0.8)
      .plan("chassis", `head-light-${side}`, "glow", across([[1.79, 0.82], [1.972, 0.505], [1.972, 0.36], [1.95, 0.36], [1.95, 0.49], [1.78, 0.79]], s), 0.585, 0.635)
      .side("chassis", `mirror-${side}`, "hull-deep", [[0.78, 1], [0.93, 1], [0.93, 1.05], [0.9, 1.08], [0.78, 1.04]], s * 0.74, s * 0.95)
      .front("chassis", `pillar-${side}`, "hull", [[s * 0.795, 0.98], [s * 0.615, 1.44], [s * 0.585, 1.44], [s * 0.765, 0.98]], -0.47, -0.33)
      .side("chassis", `screen-cheek-${side}`, "hull", [[0.28, 0.97], [0.86, 0.97], [0.28, 1.4]], s * 0.59, s * 0.7)
      .side("chassis", `rear-cheek-${side}`, "hull", [[-1.3, 0.97], [-1.72, 0.97], [-1.3, 1.36]], s * 0.58, s * 0.7);
    for (const [wheel, x] of [["wheel-f", 1.15], ["wheel-r", -1.3]] as const) {
      const hub = [x, 0.3, 0] as const, axis = [0, 0, s] as const;
      m.turned(wheel, `${wheel}-tyre-${side}`, "hull-deep", hub, axis, [[0.64, 0.235], [0.64, 0.27], [0.664, 0.294], [0.778, 0.294], [0.802, 0.27], [0.802, 0.235], [0.64, 0.235]], { material: "rubber" })
        .turned(wheel, `${wheel}-ring-${side}`, "cyan", hub, axis, [[0.797, 0.24], [0.797, 0.296], [0.812, 0.296], [0.812, 0.24], [0.797, 0.24]], { role: "body" })
        .turned(wheel, `${wheel}-ring-inner-${side}`, "cyan", hub, axis, [[0.63, 0.24], [0.63, 0.296], [0.645, 0.296], [0.645, 0.24], [0.63, 0.24]], { role: "body" })
        .turned(wheel, `${wheel}-tread-${side}`, "cyan", hub, axis, [[0.7, 0.26], [0.7, 0.3], [0.74, 0.3], [0.74, 0.26], [0.7, 0.26]], { role: "body" })
        .turned(wheel, `${wheel}-rotor-${side}`, "hull-deep", hub, axis, [[0.7, 0.085], [0.7, 0.155], [0.715, 0.17], [0.775, 0.17], [0.79, 0.155], [0.79, 0.085], [0.7, 0.085]], { material: "cast-iron" })
        .turned(wheel, `${wheel}-hub-${side}`, "magenta", hub, axis, [[0.6, 0], [0.6, 0.045], [0.79, 0.045], [0.8, 0.035], [0.8, 0]], { material: "alloy" })
        .block(wheel, `${wheel}-spoke-a-${side}`, "cyan", [x - 0.24, 0.292, s * 0.735], [x + 0.24, 0.308, s * 0.755], { material: "alloy" })
        .block(wheel, `${wheel}-spoke-b-${side}`, "cyan", [x - 0.008, 0.06, s * 0.735], [x + 0.008, 0.54, s * 0.755], { material: "alloy" });
    }
  }
  m.write({
    essence: { en: "A faceted wedge pod of stepped plates: a navy tub with raised flank panels whose door seams, belt line and sills glow cyan, a magenta flank line, a chamfered nose and tail with wrap-around white head-light and magenta tail-light bars, one visor canopy under a plated roof with a cyan roof light, and wheels that are cyan light rings around a floating dark rotor and a magenta hub.", de: "Eine facettierte Keilkapsel aus gestuften Platten: eine marineblaue Wanne mit erhabenen Flankenplatten, deren Türfugen, Gürtellinie und Schweller cyan leuchten, eine magentafarbene Flankenlinie, gefaste Front und Heck mit umlaufenden weißen Scheinwerfer- und magentafarbenen Rücklichtbalken, eine einzige Visierkanzel unter einem Plattendach mit cyanfarbenem Dachlicht und Räder als cyanfarbene Lichtringe um einen schwebenden dunklen Rotor und eine magentafarbene Nabe." },
    proportions: { en: "Length 3.93 m, width 1.68 m (1.90 m over the mirrors), height 1.50 m, wheelbase 2.45 m and wheel diameter 0.60 m as drawn; wheel arches are half octagons, the corners of nose and tail are cut at 45° in plan.", de: "Länge 3,93 m, Breite 1,68 m (1,90 m über die Spiegel), Höhe 1,50 m, Radstand 2,45 m und Raddurchmesser 0,60 m wie gezeichnet; die Radausschnitte sind halbe Achtecke, die Ecken von Front und Heck im Grundriss unter 45° geschnitten." },
    simplified: { en: "The tumblehome and the lower chamfer of the drawing are steps of plates (tub, flank, raised panel); the windscreen is a wedge between two cheek facets; bonnet and hatch are plates on their own bones and open; tyre, rim and brake are one light ring, one rotor and one hub.", de: "Die Einzüge und die untere Fase der Zeichnung sind Plattenstufen (Wanne, Flanke, erhabene Platte); die Windschutzscheibe ist ein Keil zwischen zwei Wangenfacetten; Motorhaube und Heckklappe sind Platten auf eigenen Knochen und öffnen; Reifen, Felge und Bremse sind ein Lichtring, ein Rotor und eine Nabe." },
    omitted: { en: "Door handles, wipers, number plates, fuel flap, exhaust, suspension, interior and engine.", de: "Türgriffe, Wischer, Kennzeichen, Tankklappe, Auspuff, Fahrwerk, Innenraum und Motor." },
  });
}
