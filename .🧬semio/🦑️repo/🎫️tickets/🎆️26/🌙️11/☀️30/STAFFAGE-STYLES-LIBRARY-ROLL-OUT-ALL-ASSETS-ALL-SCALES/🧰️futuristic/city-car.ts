/** 🚗️ The city car, futuristic, at 1:100, 1:200 and 1:500: the faceted wedge pod of the approval set, generalised by hand per scale (panel, module, glyph).
 * @see ../🎚️futuristic-scale-rules.md
 */
import { Drawing, Model, both, box, flip, mirror, sides } from "./🧰️board.ts";
import type { Scale, V } from "./🧰️board.ts";

const FOLDER = "🚜️vehicles/city-car";
const MATERIALS = { "hull-deep": "plastic-trim", hull: "paint", "hull-lift": "paint", visor: "glass", cyan: "glass", magenta: "glass", glow: "glass" };
const BODY: V[] = [
  [-1.85, 0.25], [-1.7, 0.25], [-1.7, 0.47], [-1.5, 0.67], [-1.1, 0.67], [-0.9, 0.47], [-0.9, 0.25], [0.75, 0.25], [0.75, 0.47], [0.95, 0.67], [1.35, 0.67], [1.55, 0.47], [1.55, 0.25], [1.86, 0.25],
  [1.965, 0.355], [1.965, 0.62], [1.862, 0.8], [0.95, 0.972], [0.3, 1.45], [0.2, 1.5], [-1.4, 1.5], [-1.5, 1.44], [-1.935, 0.835], [-1.964, 0.75], [-1.964, 0.36],
];
const BONNET: V[] = [[0.95, 0.972], [1.862, 0.8], [1.905, 0.725], [1, 0.885]];
const HATCH: V[] = [[-1.5, 1.44], [-1.935, 0.835], [-1.75, 0.835], [-1.345, 1.4]];
const CANOPY: V[] = [[0.86, 1], [0.33, 1.4], [0.24, 1.43], [-1.33, 1.43], [-1.64, 1]];
const FRONT: V[] = both([[0.62, 0.25], [0.84, 0.42], [0.84, 0.86], [0.78, 0.98], [0.6, 1.44], [0.52, 1.5]]);
const PLAN: V[] = sides([[1.965, 0.5], [1.82, 0.8], [1, 0.84], [-1.72, 0.84], [-1.964, 0.6]]);
const GREENHOUSE: V[] = sides([[0.9, 0.7], [0.86, 0.74], [-1.5, 0.74], [-1.64, 0.6]]);
const FLANK: V[] = [[-1.72, 0.47], [-1.5, 0.67], [-1.1, 0.67], [-0.9, 0.47], [-0.9, 0.42], [0.75, 0.42], [0.75, 0.47], [0.95, 0.67], [1.35, 0.67], [1.55, 0.47], [1.55, 0.845], [0.95, 0.958], [0.9, 0.98], [-1.72, 0.98]];
const WHEELS = [["wheel-f", "axle-f", 1.15], ["wheel-r", "axle-r", -1.3]] as const;
const SIDES = [["l", 1], ["r", -1]] as const;
const across = (half: number) => ({ kind: "extruded", sweep: "w", z0: -half, z1: half });
const wheelPlan = (x: number): V[] => box(x - 0.3, 0.63, x + 0.3, 0.812, 0.05);

function panel(): void {
  const d = new Drawing(FOLDER, 100);
  d.on("elevation")
    .plate("chassis", "body", "hull", 2, BODY)
    .plate("chassis", "sill", "hull-deep", 2.2, [[-0.86, 0.25], [0.71, 0.25], [0.71, 0.36], [0.65, 0.42], [-0.8, 0.42], [-0.86, 0.36]])
    .strip("chassis", "under-glow", "cyan", 2.4, box(-0.78, 0.27, 0.63, 0.31))
    .pane("chassis", "canopy", "visor", 3, CANOPY)
    .plate("chassis", "pillar", "hull", 3.2, [[-0.44, 1], [-0.3, 1], [-0.36, 1.43], [-0.5, 1.43]])
    .strip("chassis", "belt-light", "cyan", 3.4, [[-1.66, 0.94], [0.9, 0.94], [0.86, 0.975], [-1.64, 0.975]])
    .seam("chassis", "door-seam-rear", "cyan", 3.5, [[-0.4, 0.94], [-0.4, 0.42]])
    .seam("chassis", "door-seam-front", "cyan", 3.5, [[0.56, 0.94], [0.56, 0.52], [0.66, 0.42]])
    .seam("chassis", "flank-line", "magenta", 3.6, [[-0.82, 0.6], [0.42, 0.6]])
    .plate("chassis", "mirror", "hull-deep", 4, [[0.78, 1], [0.93, 1], [0.93, 1.05], [0.9, 1.08], [0.78, 1.04]])
    .plate("bonnet", "bonnet", "hull-lift", 4, BONNET)
    .plate("hatch", "hatch", "hull-lift", 4, HATCH)
    .pane("hatch", "hatch-glass", "visor", 4.2, [[-1.47, 1.33], [-1.71, 0.99], [-1.63, 0.99], [-1.4, 1.31]], null)
    .strip("chassis", "head-light", "glow", 4.5, [[1.72, 0.585], [1.965, 0.585], [1.965, 0.62], [1.956, 0.635], [1.72, 0.635]])
    .strip("chassis", "tail-light", "magenta", 4.5, box(-1.964, 0.62, -1.78, 0.67));
  for (const [wheel, , x] of WHEELS) d.ring(wheel, `${wheel}-ring`, "cyan", 5, [x, 0.3], 0.3, 0.235).ring(wheel, `${wheel}-rotor`, "hull-deep", 5.1, [x, 0.3], 0.17, 0.085);
  const tyre: V[] = box(0.63, 0, 0.75, 0.6, [0.07, 0, 0, 0.07]);
  const band: V[] = box(0.745, 0, 0.812, 0.6, [0, 0.067, 0.067, 0]);
  const lamp: V[] = box(0.36, 0.585, 0.78, 0.635);
  const wing: V[] = [[0.8, 1], [0.95, 1], [0.95, 1.05], [0.91, 1.09], [0.8, 1.05]];
  d.on("front").solid("hatch", "hatch", "hull-lift", 0.6, d.profile("hatch", HATCH), across(0.6));
  for (const [wheel, axle] of [...WHEELS].reverse()) {
    d.plate(axle, `${wheel}-0`, "hull-deep", 0.8, tyre).plate(axle, `${wheel}-1`, "hull-deep", 0.8, mirror(tyre));
    d.strip(axle, `${wheel}-ring-0`, "cyan", 0.9, band).strip(axle, `${wheel}-ring-1`, "cyan", 0.9, mirror(band));
  }
  d.plate("chassis", "body", "hull", 2, FRONT)
    .plate("chassis", "intake", "hull-deep", 2.5, both([[0.5, 0.3], [0.56, 0.36], [0.56, 0.47], [0.5, 0.53]]))
    .pane("chassis", "canopy", "visor", 3, both([[0.7, 1], [0.56, 1.4]]))
    .solid("bonnet", "bonnet", "hull-lift", 3, d.profile("bonnet", BONNET), across(0.7))
    .strip("chassis", "head-light-0", "glow", 4.5, lamp)
    .strip("chassis", "head-light-1", "glow", 4.5, mirror(lamp))
    .seam("chassis", "light-bar", "cyan", 4.4, [[-0.36, 0.61], [0.36, 0.61]])
    .plate("chassis", "mirror-0", "hull-deep", 4, wing)
    .plate("chassis", "mirror-1", "hull-deep", 4, mirror(wing));
  const wingPlan: V[] = [[0.78, 0.84], [0.93, 0.84], [0.93, 0.95], [0.84, 0.95]];
  const headPlan: V[] = box(1.9, 0.28, 1.95, 0.5);
  d.on("plan");
  for (const [wheel, axle, x] of WHEELS) d.plate(axle, `${wheel}-0`, "hull-deep", 1, wheelPlan(x)).plate(axle, `${wheel}-1`, "hull-deep", 1, flip(wheelPlan(x)));
  d.plate("chassis", "body", "hull", 2, PLAN)
    .plate("chassis", "mirror-0", "hull-deep", 2.5, wingPlan)
    .plate("chassis", "mirror-1", "hull-deep", 2.5, flip(wingPlan))
    .solid("bonnet", "bonnet", "hull-lift", 3, d.profile("bonnet", BONNET), across(0.7))
    .pane("chassis", "canopy", "visor", 3, GREENHOUSE)
    .solid("hatch", "hatch", "hull-lift", 3.5, d.profile("hatch", HATCH), across(0.6))
    .solid("hatch", "hatch-glass", "visor", 3.7, d.profile("hatch", [[-1.47, 1.33], [-1.71, 0.99], [-1.63, 0.99], [-1.4, 1.31]]), across(0.48), "detail")
    .plate("chassis", "roof", "hull-lift", 4, sides([[0.24, 0.5], [0.18, 0.56], [-1.32, 0.56], [-1.38, 0.5]]))
    .strip("chassis", "roof-light", "cyan", 4.2, box(-1.2, -0.02, 0.04, 0.02))
    .seam("chassis", "door-seam-0", "cyan", 3.4, [[-0.4, 0.6], [-0.4, 0.84]])
    .seam("chassis", "door-seam-1", "cyan", 3.4, [[-0.4, -0.6], [-0.4, -0.84]])
    .strip("chassis", "head-light-0", "glow", 4.5, headPlan)
    .strip("chassis", "head-light-1", "glow", 4.5, flip(headPlan))
    .strip("chassis", "tail-light", "magenta", 4.5, box(-1.95, -0.5, -1.9, 0.5));
  d.write({
    essence: { en: "The wedge pod at panel level: faceted hull with half-octagon arches, dark sill with under-glow, one scan-lined canopy with a pillar, cyan belt light and door seams, the magenta flank line, head-light and tail-light bars, bonnet and hatch plates, and wheels as cyan light rings around a floating rotor.", de: "Die Keilkapsel auf Paneelebene: facettierter Rumpf mit Halbachteck-Radläufen, dunkler Schweller mit Unterbodenlicht, eine Kanzel mit Scanlinien und einer Säule, cyanfarbenes Gürtellicht und Türfugen, die magentafarbene Flankenlinie, Scheinwerfer- und Rücklichtbalken, Hauben- und Heckklappenplatte und Räder als cyanfarbene Lichtringe um einen schwebenden Rotor." },
    proportions: { en: "Length 3.93 m, height 1.50 m, width 1.68 m over the hull and 1.90 m over the mirrors, wheelbase 2.45 m, wheels 0.60 m: all as measured.", de: "Länge 3,93 m, Höhe 1,50 m, Breite 1,68 m über den Rumpf und 1,90 m über die Spiegel, Radstand 2,45 m, Räder 0,60 m: alles wie gemessen." },
    simplified: { en: "Windscreen and side glass are one greenhouse pane in plan; the flank line is straight; the light ring of a wheel is one band on its outer face; the under-glow is 40 mm.", de: "Frontscheibe und Seitenglas sind im Grundriss eine Kanzelscheibe; die Flankenlinie ist gerade; der Lichtring eines Rads ist ein Band an seiner Außenseite; das Unterbodenlicht ist 40 mm stark." },
    omitted: { en: "Magenta hubs and intake light, spokes, roof line and bonnet seam, the kick of the flank line.", de: "Magentafarbene Naben und Einlasslicht, Speichen, Dachlinie und Haubenfuge, der Knick der Flankenlinie." },
  });

  const m = new Model(FOLDER, 100, MATERIALS);
  const turn = (points: readonly V[], s: number): V[] => points.map(([x, z]) => [x, s * z] as V);
  m.side("chassis", "tub", "hull", [[-1.72, 0.25], [1.55, 0.25], [1.55, 0.845], [0.95, 0.958], [0.9, 0.98], [-1.72, 0.98]], -0.62, 0.62)
    .plan("chassis", "nose-chin", "hull", [[1.5, -0.8], [1.82, -0.8], [1.965, -0.5], [1.965, 0.5], [1.82, 0.8], [1.5, 0.8]], 0.25, 0.355, { taper: [0.9, 1] })
    .plan("chassis", "nose", "hull", [[1.55, -0.84], [1.82, -0.8], [1.965, -0.5], [1.965, 0.5], [1.82, 0.8], [1.55, 0.84]], 0.355, 0.62)
    .side("chassis", "nose-deck", "hull", [[1.5, 0.61], [1.965, 0.61], [1.862, 0.788], [1.5, 0.855]], -0.8, 0.8)
    .front("chassis", "intake", "hull-deep", both([[0.5, 0.3], [0.56, 0.36], [0.56, 0.47], [0.5, 0.53]]), 1.8, 1.969)
    .block("chassis", "light-bar", "cyan", [1.96, 0.6, -0.37], [1.975, 0.62, 0.37])
    .plan("chassis", "tail-chin", "hull", [[-1.68, -0.8], [-1.72, -0.84], [-1.964, -0.6], [-1.964, 0.6], [-1.72, 0.84], [-1.68, 0.8]], 0.25, 0.36, { taper: [0.9, 1] })
    .plan("chassis", "tail", "hull", [[-1.7, -0.84], [-1.72, -0.84], [-1.964, -0.6], [-1.964, 0.6], [-1.72, 0.84], [-1.7, 0.84]], 0.36, 0.75)
    .side("chassis", "tail-deck", "hull", [[-1.7, 0.74], [-1.964, 0.74], [-1.94, 0.815], [-1.8, 0.815], [-1.745, 0.98], [-1.7, 0.98]], -0.6, 0.6)
    .plan("chassis", "tail-light", "magenta", [[-1.78, 0.787], [-1.975, 0.602], [-1.975, -0.602], [-1.78, -0.787], [-1.76, -0.77], [-1.95, -0.59], [-1.95, 0.59], [-1.76, 0.77]], 0.62, 0.67)
    .side("chassis", "cabin-rear", "hull-deep", [[-1.3, 0.97], [-1.75, 0.97], [-1.4, 1.4], [-1.3, 1.4]], -0.58, 0.58)
    .front("chassis", "canopy", "visor", both([[0.78, 0.98], [0.6, 1.44]]), -1.33, 0.3)
    .side("chassis", "windscreen", "visor", [[0.28, 0.97], [0.93, 0.97], [0.33, 1.425], [0.28, 1.425]], -0.6, 0.6)
    .plan("chassis", "roof", "hull-lift", box(-1.47, -0.61, 0.32, 0.61, 0.06), 1.42, 1.494, { taper: [1, 0.88] })
    .block("chassis", "roof-light", "cyan", [-1.2, 1.48, -0.02], [0.04, 1.5, 0.02])
    .bound("bonnet", "bonnet", "hull-lift", "zx", [[-0.7, 0], [0.7, 0], [0.7, 0.8], [0.52, 0.945], [-0.52, 0.945], [-0.7, 0.8]], -0.06, 0.012)
    .side("hatch", "hatch", "hull-lift", HATCH, -0.6, 0.6)
    .side("hatch", "hatch-glass", "visor", [[-1.5855, 1.3346], [-1.8301, 0.9946], [-1.8076, 0.978], [-1.563, 1.318]], -0.48, 0.48);
  for (const [side, s] of SIDES) {
    m.side("chassis", `flank-${side}`, "hull", FLANK, s * 0.6, s * 0.78)
      .side("chassis", `quarter-${side}`, "hull-lift", [[-1.72, 0.47], [-1.5, 0.67], [-1.1, 0.67], [-0.9, 0.47], [-0.9, 0.42], [-0.41, 0.42], [-0.41, 0.93], [-1.72, 0.93]], s * 0.76, s * 0.84)
      .side("chassis", `door-${side}`, "hull-lift", [[-0.39, 0.42], [0.644, 0.42], [0.55, 0.514], [0.55, 0.93], [-0.39, 0.93]], s * 0.76, s * 0.84)
      .side("chassis", `wing-${side}`, "hull-lift", [[0.57, 0.52], [0.67, 0.42], [0.75, 0.42], [0.75, 0.47], [0.95, 0.67], [1.35, 0.67], [1.55, 0.47], [1.55, 0.845], [1.1, 0.93], [0.57, 0.93]], s * 0.76, s * 0.84)
      .block("chassis", `door-seams-${side}`, "cyan", [-0.42, 0.44, s * 0.775], [0.58, 0.93, s * 0.825])
      .block("chassis", `belt-light-${side}`, "cyan", [-1.66, 0.93, s * 0.775], [0.9, 0.965, s * 0.85])
      .block("chassis", `flank-line-${side}`, "magenta", [-0.82, 0.585, s * 0.835], [0.42, 0.615, s * 0.852])
      .side("chassis", `sill-${side}`, "hull-deep", [[-0.86, 0.25], [0.71, 0.25], [0.71, 0.36], [0.65, 0.42], [-0.8, 0.42], [-0.86, 0.36]], s * 0.6, s * 0.8)
      .block("chassis", `under-glow-${side}`, "cyan", [-0.78, 0.27, s * 0.795], [0.63, 0.31, s * 0.812])
      .plan("chassis", `head-light-${side}`, "glow", turn([[1.79, 0.82], [1.975, 0.505], [1.975, 0.36], [1.95, 0.36], [1.95, 0.49], [1.78, 0.79]], s), 0.585, 0.635)
      .side("chassis", `mirror-${side}`, "hull-deep", [[0.78, 1], [0.93, 1], [0.93, 1.05], [0.9, 1.08], [0.78, 1.04]], s * 0.74, s * 0.95)
      .front("chassis", `pillar-${side}`, "hull", [[s * 0.795, 0.98], [s * 0.615, 1.44], [s * 0.585, 1.44], [s * 0.765, 0.98]], -0.47, -0.33)
      .side("chassis", `screen-cheek-${side}`, "hull", [[0.28, 0.97], [0.86, 0.97], [0.28, 1.4]], s * 0.59, s * 0.7)
      .side("chassis", `rear-cheek-${side}`, "hull", [[-1.3, 0.97], [-1.72, 0.97], [-1.3, 1.36]], s * 0.58, s * 0.7);
    for (const [wheel, , x] of WHEELS) {
      const hub = [x, 0.3, 0] as const, axis = [0, 0, s] as const;
      m.turned(wheel, `${wheel}-tyre-${side}`, "hull-deep", hub, axis, [[0.63, 0.2], [0.63, 0.27], [0.654, 0.294], [0.75, 0.294], [0.75, 0.2], [0.63, 0.2]], { material: "rubber" })
        .turned(wheel, `${wheel}-ring-${side}`, "cyan", hub, axis, [[0.745, 0.235], [0.745, 0.3], [0.79, 0.3], [0.812, 0.278], [0.812, 0.235], [0.745, 0.235]], { role: "body" })
        .turned(wheel, `${wheel}-rotor-${side}`, "hull-deep", hub, axis, [[0.7, 0.085], [0.7, 0.155], [0.715, 0.17], [0.775, 0.17], [0.79, 0.155], [0.79, 0.085], [0.7, 0.085]], { material: "cast-iron" });
    }
  }
  m.write({
    essence: { en: "The wedge pod in stepped hull panels: tub, flanks and three raised panels a side over lit cyan door seams, belt light and under-glow, the magenta flank line, a nose and a tail cut at 45° in plan with wrap-around head-light and tail-light bars, one visor canopy with pillars under a plated roof with its roof light, bonnet and hatch on their bones, and wheels as cyan light rings on a dark tyre core around a floating rotor.", de: "Die Keilkapsel in gestuften Rumpfpaneelen: Wanne, Flanken und je Seite drei erhabene Paneele über leuchtenden cyanfarbenen Türfugen, Gürtellicht und Unterbodenlicht, die magentafarbene Flankenlinie, Bug und Heck im Grundriss unter 45° geschnitten mit umlaufenden Scheinwerfer- und Rücklichtbalken, eine Visierkanzel mit Säulen unter einem Plattendach mit Dachlicht, Haube und Heckklappe auf ihren Knochen und Räder als cyanfarbene Lichtringe auf dunklem Reifenkern um einen schwebenden Rotor." },
    proportions: { en: "As drawn at 1:100: 3.93 × 1.68 (1.90 with mirrors) × 1.50 m, wheels 0.60 m in diameter and 0.18 m wide.", de: "Wie bei 1:100 gezeichnet: 3,93 × 1,68 (1,90 mit Spiegeln) × 1,50 m, Räder 0,60 m im Durchmesser und 0,18 m breit." },
    simplified: { en: "The roof is one tapered plate; the two door seams of a side are one lit plate behind the 20 mm panel gaps; the light ring is one chamfered band on the outer face of the tyre.", de: "Das Dach ist eine verjüngte Platte; die zwei Türfugen einer Seite sind eine Leuchtplatte hinter den 20 mm breiten Paneelfugen; der Lichtring ist ein gefastes Band an der Außenseite des Reifens." },
    omitted: { en: "Hubs, spokes, inner rings, intake light, bonnet seam, flank kick, nose shoulders.", de: "Naben, Speichen, Innenringe, Einlasslicht, Haubenfuge, Flankenknick, Bugschultern." },
  });
}

function module(): void {
  const d = new Drawing(FOLDER, 200);
  d.on("elevation")
    .plate("chassis", "body", "hull", 2, BODY)
    .pane("chassis", "canopy", "visor", 3, CANOPY, null)
    .strip("chassis", "belt-light", "cyan", 3.4, [[-1.66, 0.94], [0.9, 0.94], [0.86, 0.98], [-1.64, 0.98]])
    .strip("chassis", "flank-line", "magenta", 3.6, box(-0.82, 0.585, 0.42, 0.615))
    .plate("chassis", "mirror", "hull-deep", 4, box(0.78, 1, 0.93, 1.09, [0, 0, 0.04, 0]))
    .plate("bonnet", "bonnet", "hull-deep", 4, BONNET)
    .plate("hatch", "hatch", "hull-deep", 4, HATCH)
    .strip("chassis", "head-light", "glow", 4.5, box(1.72, 0.575, 1.965, 0.63));
  for (const [wheel, , x] of WHEELS) d.ring(wheel, `${wheel}-ring`, "cyan", 5, [x, 0.3], 0.3, 0.235);
  const tyre: V[] = box(0.63, 0, 0.75, 0.6, [0.07, 0, 0, 0.07]);
  const band: V[] = box(0.745, 0, 0.812, 0.6, [0, 0.067, 0.067, 0]);
  const lamp: V[] = box(0.36, 0.575, 0.8, 0.63);
  const wing: V[] = box(0.8, 1, 0.95, 1.09, [0, 0, 0.04, 0]);
  d.on("front").solid("hatch", "hatch", "hull-deep", 0.6, d.profile("hatch", HATCH), across(0.6));
  for (const [wheel, axle] of [...WHEELS].reverse()) {
    d.plate(axle, `${wheel}-0`, "hull-deep", 0.8, tyre).plate(axle, `${wheel}-1`, "hull-deep", 0.8, mirror(tyre));
    d.strip(axle, `${wheel}-ring-0`, "cyan", 0.9, band).strip(axle, `${wheel}-ring-1`, "cyan", 0.9, mirror(band));
  }
  d.plate("chassis", "body", "hull", 2, FRONT)
    .pane("chassis", "canopy", "visor", 3, both([[0.7, 1], [0.56, 1.4]]), null)
    .solid("bonnet", "bonnet", "hull-deep", 3, d.profile("bonnet", BONNET), across(0.7))
    .strip("chassis", "head-light-0", "glow", 4.5, lamp)
    .strip("chassis", "head-light-1", "glow", 4.5, mirror(lamp))
    .plate("chassis", "mirror-0", "hull-deep", 4, wing)
    .plate("chassis", "mirror-1", "hull-deep", 4, mirror(wing));
  const wingPlan: V[] = [[0.78, 0.84], [0.93, 0.84], [0.93, 0.95], [0.84, 0.95]];
  const headPlan: V[] = [[1.78, 0.79], [1.82, 0.8], [1.965, 0.5], [1.965, 0.36], [1.91, 0.36], [1.91, 0.49]];
  d.on("plan");
  for (const [wheel, axle, x] of WHEELS) d.plate(axle, `${wheel}-0`, "hull-deep", 1, wheelPlan(x)).plate(axle, `${wheel}-1`, "hull-deep", 1, flip(wheelPlan(x)));
  d.plate("chassis", "body", "hull", 2, PLAN)
    .plate("chassis", "mirror-0", "hull-deep", 2.5, wingPlan)
    .plate("chassis", "mirror-1", "hull-deep", 2.5, flip(wingPlan))
    .solid("bonnet", "bonnet", "hull-deep", 3, d.profile("bonnet", BONNET), across(0.7))
    .pane("chassis", "canopy", "visor", 3, GREENHOUSE, null)
    .solid("hatch", "hatch", "hull-deep", 3.5, d.profile("hatch", HATCH), across(0.6))
    .plate("chassis", "roof", "hull", 4, sides([[0.24, 0.5], [0.18, 0.56], [-1.32, 0.56], [-1.38, 0.5]]))
    .strip("chassis", "head-light-0", "glow", 4.5, headPlan)
    .strip("chassis", "head-light-1", "glow", 4.5, flip(headPlan));
  d.write({
    essence: { en: "The wedge pod at module level: one faceted hull with its arches, one plain canopy, the cyan belt light, a magenta flank strip, a white head-light bar, dark bonnet and hatch plates, and wheels as open cyan light rings.", de: "Die Keilkapsel auf Modulebene: ein facettierter Rumpf mit seinen Radläufen, eine glatte Kanzel, das cyanfarbene Gürtellicht, ein magentafarbener Flankenstreifen, ein weißer Scheinwerferbalken, dunkle Hauben- und Heckklappenplatte und Räder als offene cyanfarbene Lichtringe." },
    proportions: { en: "Length 3.93 m, height 1.50 m, width 1.68 m (1.90 m over the mirrors), wheels 0.60 m; belt light 40 mm, flank strip 30 mm, head light 55 mm.", de: "Länge 3,93 m, Höhe 1,50 m, Breite 1,68 m (1,90 m über die Spiegel), Räder 0,60 m; Gürtellicht 40 mm, Flankenstreifen 30 mm, Scheinwerfer 55 mm." },
    simplified: { en: "Sill, panels and pillar merge into hull and canopy; two navy steps; the rings are open (the arch shows through); mirrors are plain blocks.", de: "Schweller, Paneele und Säule verschmelzen mit Rumpf und Kanzel; zwei Marinestufen; die Ringe sind offen (der Radlauf scheint durch); Spiegel sind schlichte Blöcke." },
    omitted: { en: "Door seams, under-glow, tail light, rotor, intake, hatch glass, roof light, scan lines.", de: "Türfugen, Unterbodenlicht, Rücklicht, Rotor, Einlass, Heckscheibe, Dachlicht, Scanlinien." },
  });

  const m = new Model(FOLDER, 200, MATERIALS);
  m.side("chassis", "tub", "hull", [[-1.72, 0.25], [1.55, 0.25], [1.55, 0.845], [0.95, 0.958], [0.9, 0.98], [-1.72, 0.98]], -0.62, 0.62)
    .plan("chassis", "nose", "hull", [[1.5, -0.84], [1.82, -0.8], [1.965, -0.5], [1.965, 0.5], [1.82, 0.8], [1.5, 0.84]], 0.25, 0.62)
    .side("chassis", "nose-deck", "hull", [[1.5, 0.61], [1.965, 0.61], [1.862, 0.788], [1.5, 0.855]], -0.8, 0.8)
    .plan("chassis", "tail", "hull", [[-1.7, -0.84], [-1.72, -0.84], [-1.964, -0.6], [-1.964, 0.6], [-1.72, 0.84], [-1.7, 0.84]], 0.25, 0.75)
    .side("chassis", "tail-deck", "hull", [[-1.7, 0.74], [-1.964, 0.74], [-1.94, 0.815], [-1.8, 0.815], [-1.745, 0.98], [-1.7, 0.98]], -0.6, 0.6)
    .side("chassis", "cabin-rear", "hull-deep", [[-1.3, 0.97], [-1.75, 0.97], [-1.4, 1.4], [-1.3, 1.4]], -0.58, 0.58)
    .front("chassis", "canopy", "visor", both([[0.78, 0.98], [0.6, 1.44]]), -1.33, 0.3)
    .side("chassis", "windscreen", "visor", [[0.28, 0.97], [0.93, 0.97], [0.33, 1.425], [0.28, 1.425]], -0.6, 0.6)
    .plan("chassis", "roof", "hull", box(-1.47, -0.61, 0.32, 0.61, 0.06), 1.42, 1.494, { taper: [1, 0.88] })
    .bound("bonnet", "bonnet", "hull-deep", "zx", [[-0.7, 0], [0.7, 0], [0.7, 0.8], [0.52, 0.945], [-0.52, 0.945], [-0.7, 0.8]], -0.06, 0.012, { material: "paint" })
    .side("hatch", "hatch", "hull-deep", HATCH, -0.6, 0.6, { material: "paint" })
    .plan("chassis", "head-light", "glow", [[1.78, -0.79], [1.83, -0.805], [1.975, -0.505], [1.975, 0.505], [1.83, 0.805], [1.78, 0.79], [1.91, 0.49], [1.91, -0.49]], 0.575, 0.63);
  for (const [side, s] of SIDES) {
    m.side("chassis", `flank-${side}`, "hull", FLANK, s * 0.6, s * 0.84)
      .block("chassis", `belt-light-${side}`, "cyan", [-1.66, 0.93, s * 0.78], [0.9, 0.97, s * 0.86])
      .block("chassis", `flank-line-${side}`, "magenta", [-0.82, 0.585, s * 0.82], [0.42, 0.615, s * 0.86])
      .block("chassis", `mirror-${side}`, "hull-deep", [0.78, 1, s * 0.74], [0.93, 1.09, s * 0.95]);
    for (const [wheel, , x] of WHEELS) {
      const hub = [x, 0.3, 0] as const, axis = [0, 0, s] as const;
      m.turned(wheel, `${wheel}-tyre-${side}`, "hull-deep", hub, axis, [[0.63, 0.15], [0.63, 0.27], [0.654, 0.294], [0.75, 0.294], [0.75, 0.15], [0.63, 0.15]], { material: "rubber" })
        .turned(wheel, `${wheel}-ring-${side}`, "cyan", hub, axis, [[0.745, 0.235], [0.745, 0.3], [0.79, 0.3], [0.812, 0.278], [0.812, 0.235], [0.745, 0.235]], { role: "body" });
    }
  }
  m.write({
    essence: { en: "The wedge pod in 32 solids: tub and flanks with arches, a nose and a tail cut at 45° in plan under their decks, one visor canopy under a tapered roof, bonnet and hatch on their bones, a wrap-around head-light bar, belt lights, magenta flank strips, mirrors, and wheels as cyan light rings on a dark tyre core.", de: "Die Keilkapsel in 32 Körpern: Wanne und Flanken mit Radläufen, Bug und Heck im Grundriss unter 45° geschnitten unter ihren Decks, eine Visierkanzel unter verjüngtem Dach, Haube und Heckklappe auf ihren Knochen, ein umlaufender Scheinwerferbalken, Gürtellichter, magentafarbene Flankenstreifen, Spiegel und Räder als cyanfarbene Lichtringe auf dunklem Reifenkern." },
    proportions: { en: "As drawn at 1:200: 3.93 × 1.68 (1.90) × 1.50 m, wheels 0.60 m.", de: "Wie bei 1:200 gezeichnet: 3,93 × 1,68 (1,90) × 1,50 m, Räder 0,60 m." },
    simplified: { en: "One flank plate a side instead of flank and three panels; the head light is one bar round the nose; lights stand 20 mm proud.", de: "Je Seite eine Flankenplatte statt Flanke und drei Paneelen; der Scheinwerfer ist ein Balken um den Bug; Lichter stehen 20 mm vor." },
    omitted: { en: "Sill, door seams, under-glow, tail light, pillars, cheeks, rotor, intake, roof light.", de: "Schweller, Türfugen, Unterbodenlicht, Rücklicht, Säulen, Wangen, Rotor, Einlass, Dachlicht." },
  });
}

function glyph(): void {
  const d = new Drawing(FOLDER, 500);
  d.on("elevation")
    .plate("chassis", "body", "hull", 2, BODY)
    .plate("chassis", "canopy", "visor", 3, CANOPY)
    .plate("chassis", "flank-line", "magenta", 3.6, box(-0.82, 0.57, 0.6, 0.645))
    .plate("bonnet", "bonnet", "hull-deep", 4, [[0.95, 0.972], [1.862, 0.8], [1.905, 0.7], [1, 0.86]])
    .plate("hatch", "hatch", "hull-deep", 4, [[-1.5, 1.44], [-1.935, 0.835], [-1.72, 0.835], [-1.33, 1.4]]);
  for (const [wheel, , x] of WHEELS) d.ring(wheel, `${wheel}-ring`, "cyan", 5, [x, 0.3], 0.3, 0.175);
  const tyre: V[] = box(0.63, 0, 0.812, 0.6, 0.07);
  const wing: V[] = box(0.8, 1, 0.95, 1.1);
  d.on("front").solid("hatch", "hatch", "hull-deep", 0.6, d.profile("hatch", [[-1.5, 1.44], [-1.935, 0.835], [-1.72, 0.835], [-1.33, 1.4]]), across(0.6));
  for (const [wheel, axle] of [...WHEELS].reverse()) d.plate(axle, `${wheel}-0`, "cyan", 0.8, tyre).plate(axle, `${wheel}-1`, "cyan", 0.8, mirror(tyre));
  d.plate("chassis", "body", "hull", 2, FRONT)
    .plate("chassis", "canopy", "visor", 3, both([[0.7, 1], [0.56, 1.4]]))
    .solid("bonnet", "bonnet", "hull-deep", 3, d.profile("bonnet", [[0.95, 0.972], [1.862, 0.8], [1.905, 0.7], [1, 0.86]]), across(0.7))
    .plate("chassis", "mirror-0", "hull-deep", 4, wing)
    .plate("chassis", "mirror-1", "hull-deep", 4, mirror(wing));
  const wingPlan: V[] = box(0.78, 0.8, 0.93, 0.95);
  d.on("plan");
  for (const [wheel, axle, x] of WHEELS) d.plate(axle, `${wheel}-0`, "cyan", 1, wheelPlan(x)).plate(axle, `${wheel}-1`, "cyan", 1, flip(wheelPlan(x)));
  d.plate("chassis", "body", "hull", 2, PLAN)
    .plate("chassis", "mirror-0", "hull-deep", 2.5, wingPlan)
    .plate("chassis", "mirror-1", "hull-deep", 2.5, flip(wingPlan))
    .solid("bonnet", "bonnet", "hull-deep", 3, d.profile("bonnet", [[0.95, 0.972], [1.862, 0.8], [1.905, 0.7], [1, 0.86]]), across(0.7))
    .plate("chassis", "canopy", "visor", 3, GREENHOUSE)
    .solid("hatch", "hatch", "hull-deep", 3.5, d.profile("hatch", [[-1.5, 1.44], [-1.935, 0.835], [-1.72, 0.835], [-1.33, 1.4]]), across(0.6))
    .plate("chassis", "roof", "hull", 4, sides([[0.24, 0.5], [0.18, 0.56], [-1.32, 0.56], [-1.38, 0.5]]));
  d.write({
    essence: { en: "The wedge pod as a glyph: one faceted navy hull with its arches, a teal canopy, dark bonnet and hatch plates, a magenta flank band, and two cyan light rings for wheels.", de: "Die Keilkapsel als Zeichen: ein facettierter marineblauer Rumpf mit seinen Radläufen, eine petrolfarbene Kanzel, dunkle Hauben- und Heckklappenplatte, ein magentafarbenes Flankenband und zwei cyanfarbene Lichtringe als Räder." },
    proportions: { en: "Length 3.93 m, height 1.50 m, width 1.68 m (1.90 m over the mirrors), wheels 0.60 m with a ring of 125 mm (0.25 mm on paper), flank band 75 mm.", de: "Länge 3,93 m, Höhe 1,50 m, Breite 1,68 m (1,90 m über die Spiegel), Räder 0,60 m mit einem Ring von 125 mm (0,25 mm auf dem Papier), Flankenband 75 mm." },
    simplified: { en: "The wheel is nothing but its light ring; bonnet and hatch are thickened to 125 and 215 mm; the flank line is a band.", de: "Das Rad ist nur noch sein Lichtring; Haube und Heckklappe sind auf 125 und 215 mm verstärkt; die Flankenlinie ist ein Band." },
    omitted: { en: "Belt light, head and tail lights, sill, pillar, tyres, every seam.", de: "Gürtellicht, Scheinwerfer und Rücklichter, Schweller, Säule, Reifen, jede Fuge." },
  });

  const m = new Model(FOLDER, 500, MATERIALS);
  m.side("chassis", "tub", "hull", [[-1.72, 0.25], [1.55, 0.25], [1.55, 0.845], [0.95, 0.958], [0.9, 0.98], [-1.72, 0.98]], -0.62, 0.62)
    .plan("chassis", "nose", "hull", [[1.5, -0.84], [1.82, -0.8], [1.965, -0.5], [1.965, 0.5], [1.82, 0.8], [1.5, 0.84]], 0.25, 0.62)
    .side("chassis", "nose-deck", "hull", [[1.5, 0.61], [1.965, 0.61], [1.862, 0.788], [1.5, 0.855]], -0.8, 0.8)
    .plan("chassis", "tail", "hull", [[-1.7, -0.84], [-1.72, -0.84], [-1.964, -0.6], [-1.964, 0.6], [-1.72, 0.84], [-1.7, 0.84]], 0.25, 0.8)
    .side("chassis", "cabin-rear", "hull-deep", [[-1.3, 0.97], [-1.8, 0.97], [-1.4, 1.4], [-1.3, 1.4]], -0.58, 0.58)
    .front("chassis", "canopy", "visor", both([[0.78, 0.98], [0.6, 1.44]]), -1.33, 0.3, { role: "body" })
    .side("chassis", "windscreen", "visor", [[0.28, 0.97], [0.93, 0.97], [0.33, 1.425], [0.28, 1.425]], -0.6, 0.6, { role: "body" })
    .plan("chassis", "roof", "hull", box(-1.47, -0.61, 0.32, 0.61, 0.1), 1.42, 1.494, { taper: [1, 0.88] })
    .bound("bonnet", "bonnet", "hull-deep", "zx", [[-0.7, 0], [0.7, 0], [0.7, 0.8], [0.52, 0.945], [-0.52, 0.945], [-0.7, 0.8]], -0.09, 0.012, { material: "paint" })
    .side("hatch", "hatch", "hull-deep", [[-1.5, 1.44], [-1.935, 0.835], [-1.72, 0.835], [-1.33, 1.4]], -0.6, 0.6, { material: "paint" });
  for (const [side, s] of SIDES) {
    m.side("chassis", `flank-${side}`, "hull", FLANK, s * 0.6, s * 0.84)
      .block("chassis", `flank-line-${side}`, "magenta", [-0.82, 0.57, s * 0.8], [0.6, 0.645, s * 0.86], { role: "body" })
      .block("chassis", `mirror-${side}`, "hull-deep", [0.78, 1, s * 0.8], [0.93, 1.1, s * 0.95]);
    for (const [wheel, , x] of WHEELS) m.turned(wheel, `${wheel}-ring-${side}`, "cyan", [x, 0.3, 0], [0, 0, s], [[0.63, 0.175], [0.63, 0.23], [0.7, 0.3], [0.742, 0.3], [0.812, 0.23], [0.812, 0.175], [0.63, 0.175]], { role: "body" });
  }
  m.write({
    essence: { en: "The wedge pod in 20 solids: tub and flanks with arches, chamfered nose and tail, a visor canopy under a roof plate, bonnet and hatch on their bones, magenta flank bands, mirrors, and four cyan light rings as wheels.", de: "Die Keilkapsel in 20 Körpern: Wanne und Flanken mit Radläufen, gefaster Bug und gefastes Heck, eine Visierkanzel unter einer Dachplatte, Haube und Heckklappe auf ihren Knochen, magentafarbene Flankenbänder, Spiegel und vier cyanfarbene Lichtringe als Räder." },
    proportions: { en: "As drawn at 1:500: 3.93 × 1.68 (1.90) × 1.50 m, light rings 0.60 m across and 0.18 m wide.", de: "Wie bei 1:500 gezeichnet: 3,93 × 1,68 (1,90) × 1,50 m, Lichtringe 0,60 m im Durchmesser und 0,18 m breit." },
    simplified: { en: "A wheel is one chamfered ring; the tail is one block under the hatch.", de: "Ein Rad ist ein gefaster Ring; das Heck ist ein Block unter der Heckklappe." },
    omitted: { en: "Tyres, lights other than the rings, sill, pillars, decks of the tail.", de: "Reifen, Lichter außer den Ringen, Schweller, Säulen, Heckdecks." },
  });
}

/** 🚗️ Writes the scales asked for. */
export function cityCar(scales: readonly Scale[]): void {
  if (scales.includes(100)) panel();
  if (scales.includes(200)) module();
  if (scales.includes(500)) glyph();
}
