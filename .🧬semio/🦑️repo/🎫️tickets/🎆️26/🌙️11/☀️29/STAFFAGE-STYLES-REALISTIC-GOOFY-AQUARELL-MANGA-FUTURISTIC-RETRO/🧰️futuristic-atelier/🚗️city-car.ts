/** 🚗️ The city car, hand-drawn futuristic: a faceted wedge pod with one scan-lined canopy, light bars for lamps and light rings for wheels. */
import { Drawing, both, box, flip, mirror, sides } from "./🧰️board.ts";
import type { V } from "./🧰️board.ts";

export function cityCar(): void {
  const d = new Drawing("🚜️vehicles/city-car");
  const body: V[] = [
    [-1.85, 0.25], [-1.7, 0.25], [-1.7, 0.47], [-1.5, 0.67], [-1.1, 0.67], [-0.9, 0.47], [-0.9, 0.25], [0.75, 0.25], [0.75, 0.47], [0.95, 0.67], [1.35, 0.67], [1.55, 0.47], [1.55, 0.25], [1.86, 0.25],
    [1.965, 0.355], [1.965, 0.62], [1.862, 0.8], [0.95, 0.972], [0.3, 1.45], [0.2, 1.5], [-1.4, 1.5], [-1.5, 1.44], [-1.935, 0.835], [-1.964, 0.75], [-1.964, 0.36],
  ];
  const bonnet: V[] = [[0.95, 0.972], [1.862, 0.8], [1.905, 0.725], [1, 0.885]];
  const hatch: V[] = [[-1.5, 1.44], [-1.935, 0.835], [-1.75, 0.835], [-1.345, 1.4]];
  const hatchGlass: V[] = [[-1.47, 1.33], [-1.71, 0.99], [-1.63, 0.99], [-1.4, 1.31]];
  const across = (half: number) => ({ kind: "extruded", sweep: "w", z0: -half, z1: half });
  d.on("elevation")
    .plate("chassis", "body", "hull", 2, body)
    .plate("chassis", "sill", "hull-deep", 2.2, [[-0.86, 0.25], [0.71, 0.25], [0.71, 0.36], [0.65, 0.42], [-0.8, 0.42], [-0.86, 0.36]])
    .strip("chassis", "under-glow", "cyan", 2.4, box(-0.78, 0.275, 0.63, 0.305))
    .pane("chassis", "canopy", "visor", 3, [[0.86, 1], [0.33, 1.4], [0.24, 1.43], [-1.33, 1.43], [-1.64, 1]])
    .plate("chassis", "pillar", "hull", 3.2, [[-0.44, 1], [-0.3, 1], [-0.36, 1.43], [-0.5, 1.43]])
    .strip("chassis", "belt-light", "cyan", 3.4, [[-1.66, 0.945], [0.9, 0.945], [0.86, 0.975], [-1.64, 0.975]])
    .seam("chassis", "door-seam-rear", "cyan", 3.5, [[-0.4, 0.945], [-0.4, 0.42]])
    .seam("chassis", "door-seam-front", "cyan", 3.5, [[0.56, 0.945], [0.56, 0.52], [0.66, 0.42]])
    .seam("chassis", "flank-line", "magenta", 3.6, [[-0.82, 0.6], [0.36, 0.6], [0.48, 0.72]])
    .plate("chassis", "mirror", "hull-deep", 4, [[0.78, 1], [0.93, 1], [0.93, 1.05], [0.9, 1.08], [0.78, 1.04]])
    .plate("bonnet", "bonnet", "hull-lift", 4, bonnet)
    .plate("hatch", "hatch", "hull-lift", 4, hatch)
    .pane("hatch", "hatch-glass", "visor", 4.2, hatchGlass, null)
    .strip("chassis", "head-light", "glow", 4.5, [[1.72, 0.585], [1.965, 0.585], [1.965, 0.62], [1.956, 0.635], [1.72, 0.635]])
    .strip("chassis", "tail-light", "magenta", 4.5, box(-1.964, 0.62, -1.78, 0.67));
  for (const [bone, x] of [["wheel-f", 1.15], ["wheel-r", -1.3]] as const) {
    d.ring(bone, `${bone}-ring`, "cyan", 5, [x, 0.3], 0.3, 0.235)
      .ring(bone, `${bone}-rotor`, "hull-deep", 5.1, [x, 0.3], 0.17, 0.085)
      .disc(bone, `${bone}-hub`, "magenta", 5.2, [x, 0.3], 0.045)
      .seam(bone, `${bone}-spoke-a`, "cyan", 5.15, [[x - 0.235, 0.3], [x - 0.17, 0.3]])
      .seam(bone, `${bone}-spoke-b`, "cyan", 5.15, [[x + 0.17, 0.3], [x + 0.235, 0.3]])
      .seam(bone, `${bone}-spoke-c`, "cyan", 5.15, [[x, 0.065], [x, 0.13]])
      .seam(bone, `${bone}-spoke-d`, "cyan", 5.15, [[x, 0.47], [x, 0.535]]);
  }
  const tyre: V[] = box(0.63, 0, 0.812, 0.6, 0.07);
  const tread: V[] = box(0.7, 0.03, 0.74, 0.57);
  const lamp: V[] = box(0.36, 0.585, 0.78, 0.635);
  const wing: V[] = [[0.8, 1], [0.95, 1], [0.95, 1.05], [0.91, 1.09], [0.8, 1.05]];
  d.on("front")
    .solid("hatch", "hatch", "hull-lift", 0.6, d.profile("hatch", hatch), across(0.6))
    .plate("axle-r", "wheel-r-0", "hull-deep", 0.8, tyre)
    .plate("axle-r", "wheel-r-1", "hull-deep", 0.8, mirror(tyre))
    .plate("axle-f", "wheel-f-0", "hull-deep", 1, tyre)
    .plate("axle-f", "wheel-f-1", "hull-deep", 1, mirror(tyre))
    .strip("axle-f", "wheel-f-ring-0", "cyan", 1.2, tread)
    .strip("axle-f", "wheel-f-ring-1", "cyan", 1.2, mirror(tread))
    .plate("chassis", "body", "hull", 2, both([[0.62, 0.25], [0.84, 0.42], [0.84, 0.86], [0.78, 0.98], [0.6, 1.44], [0.52, 1.5]]))
    .plate("chassis", "intake", "hull-deep", 2.5, both([[0.5, 0.3], [0.56, 0.36], [0.56, 0.47], [0.5, 0.53]]))
    .strip("chassis", "intake-light", "magenta", 2.7, box(-0.3, 0.4, 0.3, 0.428))
    .pane("chassis", "canopy", "visor", 3, both([[0.7, 1], [0.56, 1.4]]))
    .seam("chassis", "roof-line", "cyan", 3.2, [[-0.5, 1.45], [0.5, 1.45]])
    .solid("bonnet", "bonnet", "hull-lift", 3, d.profile("bonnet", bonnet), across(0.7))
    .seam("bonnet", "bonnet-seam", "cyan", 3.2, [[0, 0.8], [0, 0.972]])
    .strip("chassis", "head-light-0", "glow", 4.5, lamp)
    .strip("chassis", "head-light-1", "glow", 4.5, mirror(lamp))
    .seam("chassis", "light-bar", "cyan", 4.4, [[-0.36, 0.61], [0.36, 0.61]])
    .plate("chassis", "mirror-0", "hull-deep", 4, wing)
    .plate("chassis", "mirror-1", "hull-deep", 4, mirror(wing));
  const wheelPlan = (x: number): V[] => box(x - 0.3, 0.63, x + 0.3, 0.812, 0.05);
  const glassSide: V[] = [[0.28, 0.6], [-1.36, 0.6], [-1.5, 0.74], [0.86, 0.74]];
  const wingPlan: V[] = [[0.78, 0.84], [0.93, 0.84], [0.93, 0.95], [0.84, 0.95]];
  const headPlan: V[] = box(1.9, 0.28, 1.95, 0.5);
  d.on("plan")
    .plate("axle-f", "wheel-f-0", "hull-deep", 1, wheelPlan(1.15))
    .plate("axle-f", "wheel-f-1", "hull-deep", 1, flip(wheelPlan(1.15)))
    .plate("axle-r", "wheel-r-0", "hull-deep", 1, wheelPlan(-1.3))
    .plate("axle-r", "wheel-r-1", "hull-deep", 1, flip(wheelPlan(-1.3)))
    .plate("chassis", "body", "hull", 2, sides([[1.965, 0.5], [1.82, 0.8], [1, 0.84], [-1.72, 0.84], [-1.964, 0.6]]))
    .plate("chassis", "mirror-0", "hull-deep", 2.5, wingPlan)
    .plate("chassis", "mirror-1", "hull-deep", 2.5, flip(wingPlan))
    .solid("bonnet", "bonnet", "hull-lift", 3, d.profile("bonnet", bonnet), across(0.7))
    .seam("bonnet", "bonnet-seam", "cyan", 3.2, [[0.95, 0], [1.86, 0]])
    .pane("chassis", "canopy", "visor", 3, sides([[0.9, 0.7], [0.32, 0.58]]))
    .pane("chassis", "glass-0", "visor", 3, glassSide, null)
    .pane("chassis", "glass-1", "visor", 3, flip(glassSide), null)
    .solid("hatch", "hatch", "hull-lift", 3.5, d.profile("hatch", hatch), across(0.6))
    .solid("hatch", "hatch-glass", "visor", 3.7, d.profile("hatch", hatchGlass), across(0.48), "detail")
    .plate("chassis", "roof", "hull-lift", 4, sides([[0.24, 0.5], [0.18, 0.56], [-1.32, 0.56], [-1.38, 0.5]]))
    .strip("chassis", "roof-light", "cyan", 4.2, box(-1.2, -0.02, 0.04, 0.02))
    .seam("chassis", "door-seam-0", "cyan", 3.4, [[-0.4, 0.6], [-0.4, 0.84]])
    .seam("chassis", "door-seam-1", "cyan", 3.4, [[-0.4, -0.6], [-0.4, -0.84]])
    .strip("chassis", "head-light-0", "glow", 4.5, headPlan)
    .strip("chassis", "head-light-1", "glow", 4.5, flip(headPlan))
    .strip("chassis", "tail-light", "magenta", 4.5, box(-1.95, -0.5, -1.9, 0.5));
  d.write(
    {
      essence: { en: "A faceted wedge pod: one navy hull cut by 45° wheel arches, a single scan-lined visor canopy, a cyan belt light, a white head-light bar, a magenta tail bar, and wheels drawn as cyan light rings with a floating rotor and a magenta hub.", de: "Eine facettierte Keilkapsel: ein marineblauer Rumpf mit 45°-Radausschnitten, eine einzige Visierkanzel mit Abtastzeilen, ein cyanfarbenes Gürtellicht, ein weißer Scheinwerferbalken, ein magentafarbener Heckbalken und Räder als cyanfarbene Lichtringe mit schwebendem Rotor und magentafarbener Nabe." },
      proportions: { en: "Length 3.93 m, width 1.90 m over the mirrors, height 1.50 m, wheelbase 2.45 m and wheel diameter 0.60 m are the measured ones; every curve of the body is a straight facet, wheel arches are half octagons.", de: "Länge 3,93 m, Breite 1,90 m über die Spiegel, Höhe 1,50 m, Radstand 2,45 m und Raddurchmesser 0,60 m sind die gemessenen; jede Rundung der Karosserie ist eine gerade Facette, die Radausschnitte sind halbe Achtecke." },
      simplified: { en: "Windscreen, side windows and roof glass are one canopy, bumpers and doors one hull with two seams, tyres and rims one light ring; bonnet and hatch stay separate plates on their bones, swept across the car in front and plan, so they still open in every view.", de: "Windschutzscheibe, Seitenfenster und Dachglas sind eine Kanzel, Stoßfänger und Türen ein Rumpf mit zwei Fugen, Reifen und Felgen ein Lichtring; Motorhaube und Heckklappe bleiben eigene Platten auf ihren Knochen, in Vorderansicht und Grundriss quer über den Wagen gezogen, und öffnen weiterhin in jeder Ansicht." },
      omitted: { en: "Door handles, wipers, number plates, fuel flap, spokes of the rims, interior.", de: "Türgriffe, Wischer, Kennzeichen, Tankklappe, Felgenspeichen, Innenraum." },
    },
    { en: "Drawn by hand for the futuristic style on the rig of the asset (chassis, bonnet, hatch, axles, wheels).", de: "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet (Fahrgestell, Motorhaube, Heckklappe, Achsen, Räder)." },
  );
}
