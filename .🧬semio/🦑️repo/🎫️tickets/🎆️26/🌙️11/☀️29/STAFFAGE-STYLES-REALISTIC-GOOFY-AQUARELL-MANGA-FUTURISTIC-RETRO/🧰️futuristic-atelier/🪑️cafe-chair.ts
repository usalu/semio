/** 🪑️ The café chair, hand-drawn futuristic: strut plates, a chamfered seat slab with a magenta edge light, a split back shield and light bars for stretchers. */
import { Drawing, box, both, flip, mirror } from "./🧰️board.ts";
import type { V } from "./🧰️board.ts";

export function cafeChair(): void {
  const d = new Drawing("🛋️furniture/cafe-chair", { body: 0.1, detail: 0.08 });
  d.on("elevation")
    .plate("leg-rear", "leg-rear", "hull", 2, [[-0.013, 0], [0.037, 0], [0.093, 0.4], [0.043, 0.4]])
    .plate("leg-front", "leg-front", "hull", 2, [[0.418, 0], [0.468, 0], [0.452, 0.4], [0.402, 0.4]])
    .strip("stretcher", "light-bar", "cyan", 2.5, box(0.105, 0.139, 0.375, 0.161))
    .plate("back", "back-post", "hull-deep", 3, [[0.046, 0.443], [0.078, 0.447], [0.018, 0.875], [-0.012, 0.872]])
    .plate("seat", "seat", "hull-lift", 4, [[0.03, 0.435], [0.065, 0.4], [0.44, 0.4], [0.475, 0.435], [0.475, 0.467], [0.03, 0.455]])
    .strip("seat", "seat-light", "magenta", 4.2, box(0.09, 0.41, 0.42, 0.428))
    .plate("back", "back-lower", "hull", 5, [[0.074, 0.558], [0.062, 0.647], [0.018, 0.641], [0.031, 0.552]])
    .plate("back", "back-upper", "hull", 5, [[0.055, 0.697], [0.033, 0.855], [0.007, 0.875], [-0.013, 0.872], [0.011, 0.691]]);
  const rear: V[] = box(0.172, 0, 0.212, 0.42);
  const post: V[] = box(0.175, 0.44, 0.207, 0.874, [0, 0, 0.012, 0]);
  const front: V[] = [[0.181, 0], [0.223, 0], [0.205, 0.4], [0.163, 0.4]];
  const node: V[] = box(0.182, 0.139, 0.21, 0.161);
  d.on("front")
    .plate("leg-rear", "leg-rear-0", "hull", 1, rear)
    .plate("leg-rear", "leg-rear-1", "hull", 1, mirror(rear))
    .plate("back", "back-post-0", "hull-deep", 1, post)
    .plate("back", "back-post-1", "hull-deep", 1, mirror(post))
    .plate("back", "back-lower", "hull", 2, box(-0.175, 0.553, 0.175, 0.646, 0.02))
    .plate("back", "back-upper", "hull", 2.5, box(-0.175, 0.692, 0.175, 0.874, [0, 0, 0.05, 0.05]))
    .strip("back", "back-light", "cyan", 2.7, box(-0.11, 0.8, 0.11, 0.818))
    .seam("back", "back-seam", "cyan", 2.6, [[-0.175, 0.74], [-0.14, 0.74], [-0.11, 0.71], [0.11, 0.71], [0.14, 0.74], [0.175, 0.74]])
    .plate("leg-front", "leg-front-0", "hull", 4, front)
    .plate("leg-front", "leg-front-1", "hull", 4, mirror(front))
    .strip("stretcher", "light-bar-0", "cyan", 4.5, node)
    .strip("stretcher", "light-bar-1", "cyan", 4.5, mirror(node))
    .plate("seat", "seat", "hull-lift", 5, both([[0.18, 0.4], [0.215, 0.435], [0.215, 0.467]]))
    .strip("seat", "seat-light", "magenta", 5.2, box(-0.15, 0.41, 0.15, 0.428));
  const rearFoot: V[] = box(-0.013, 0.172, 0.037, 0.212);
  const frontFoot: V[] = box(0.418, 0.181, 0.468, 0.223);
  const bar: V[] = box(0.105, 0.185, 0.375, 0.207);
  const postPlan: V[] = box(-0.012, 0.175, 0.078, 0.207);
  const inset: V[] = box(0.1, -0.15, 0.4, 0.15, 0.04);
  d.on("plan")
    .plate("leg-rear", "leg-rear-0", "hull", 1, rearFoot)
    .plate("leg-rear", "leg-rear-1", "hull", 1, flip(rearFoot))
    .plate("leg-front", "leg-front-0", "hull", 1, frontFoot)
    .plate("leg-front", "leg-front-1", "hull", 1, flip(frontFoot))
    .strip("stretcher", "light-bar-0", "cyan", 1.5, bar)
    .strip("stretcher", "light-bar-1", "cyan", 1.5, flip(bar))
    .plate("seat", "seat", "hull-lift", 3, [[0.03, -0.185], [0.06, -0.215], [0.425, -0.215], [0.475, -0.165], [0.475, 0.165], [0.425, 0.215], [0.06, 0.215], [0.03, 0.185]])
    .seam("seat", "seat-seam", "cyan", 3.2, [...inset, inset[0]!])
    .strip("seat", "seat-light", "magenta", 3.3, box(0.443, -0.14, 0.461, 0.14))
    .plate("back", "back-post-0", "hull-deep", 4, postPlan)
    .plate("back", "back-post-1", "hull-deep", 4, flip(postPlan))
    .plate("back", "back-lower", "hull", 5, box(0.018, -0.175, 0.074, 0.175))
    .plate("back", "back-upper", "hull", 6, box(-0.013, -0.175, 0.055, 0.175, [0.02, 0, 0, 0.02]))
    .strip("back", "back-light", "cyan", 6.2, box(0.012, -0.11, 0.03, 0.11));
  d.write(
    {
      essence: { en: "A hard-surface chair: four navy strut plates, a chamfered seat slab with a magenta light along its edge, a back shield split into two plates on dark posts with a cyan light slot, and the stretchers replaced by two cyan light bars that hover between the legs without touching them.", de: "Ein Stuhl aus harten Flächen: vier marineblaue Strebenplatten, eine gefaste Sitzplatte mit magentafarbenem Kantenlicht, ein Rückenschild aus zwei Platten auf dunklen Pfosten mit cyanfarbenem Lichtschlitz, und statt der Stege zwei cyanfarbene Lichtbalken, die zwischen den Beinen schweben, ohne sie zu berühren." },
      proportions: { en: "Seat height 0.467 m, total height 0.875 m, depth 0.488 m and width 0.446 m follow the measured chair; tubes of 22 mm became plates of 50 mm (posts 32 mm) so they print as filled plates, corners are 45° chamfers.", de: "Sitzhöhe 0,467 m, Gesamthöhe 0,875 m, Tiefe 0,488 m und Breite 0,446 m folgen dem gemessenen Stuhl; die 22-mm-Rohre wurden zu 50-mm-Platten (Pfosten 32 mm), damit sie als gefüllte Platten drucken, Ecken sind 45°-Fasen." },
      simplified: { en: "Bent tube legs are straight tapered plates, seat pad and apron one slab, the curved back panels two flat plates.", de: "Gebogene Rohrbeine sind gerade, verjüngte Platten, Sitzpolster und Zarge eine Platte, die gewölbten Rückenbretter zwei ebene Platten." },
      omitted: { en: "Wood grain, tube bends, glides.", de: "Holzmaserung, Rohrbögen, Gleiter." },
    },
    { en: "Drawn by hand for the futuristic style on the rig of the asset (legs, stretcher, seat, back).", de: "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet (Beine, Steg, Sitz, Lehne)." },
  );
}
