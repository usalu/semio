/** 🪑️ The café chair, futuristic, at 1:100, 1:200 and 1:500: the plate chair of the approval set, generalised by hand per scale (panel, module, glyph).
 * @see ../🎚️futuristic-scale-rules.md
 */
import { Drawing, Model, both, box, flip, mirror } from "./🧰️board.ts";
import type { Scale, V } from "./🧰️board.ts";

const FOLDER = "🛋️furniture/cafe-chair";
const MATERIALS = { "hull-deep": "steel-tube", hull: "steel-tube", "hull-lift": "beech-timber", cyan: "polyamide-glide", magenta: "polyamide-glide" };
const SEAT: V[] = [[0.03, -0.185], [0.06, -0.215], [0.425, -0.215], [0.475, -0.165], [0.475, 0.165], [0.425, 0.215], [0.06, 0.215], [0.03, 0.185]];

function panel(): void {
  const d = new Drawing(FOLDER, 100, { body: 0.09, detail: 0.07 });
  d.on("elevation")
    .plate("leg-rear", "leg-rear", "hull", 2, [[-0.013, 0], [0.037, 0], [0.093, 0.4], [0.043, 0.4]])
    .plate("leg-front", "leg-front", "hull", 2, [[0.418, 0], [0.468, 0], [0.452, 0.4], [0.402, 0.4]])
    .strip("stretcher", "light-bar", "cyan", 2.5, box(0.105, 0.135, 0.375, 0.165))
    .plate("back", "back-post", "hull-deep", 3, [[0.046, 0.443], [0.078, 0.447], [0.018, 0.875], [-0.012, 0.872]])
    .plate("seat", "seat", "hull-lift", 4, [[0.03, 0.435], [0.065, 0.4], [0.44, 0.4], [0.475, 0.435], [0.475, 0.467], [0.03, 0.455]])
    .strip("seat", "seat-light", "magenta", 4.2, box(0.09, 0.408, 0.42, 0.43))
    .plate("back", "shield", "hull", 5, [[0.074, 0.558], [0.033, 0.855], [0.007, 0.875], [-0.013, 0.872], [0.031, 0.552]]);
  const rear: V[] = box(0.172, 0, 0.212, 0.42);
  const post: V[] = box(0.175, 0.44, 0.207, 0.6);
  const front: V[] = [[0.181, 0], [0.223, 0], [0.205, 0.4], [0.163, 0.4]];
  const node: V[] = box(0.18, 0.135, 0.212, 0.165);
  d.on("front")
    .plate("leg-rear", "leg-rear-0", "hull", 1, rear)
    .plate("leg-rear", "leg-rear-1", "hull", 1, mirror(rear))
    .plate("back", "back-post-0", "hull-deep", 1, post)
    .plate("back", "back-post-1", "hull-deep", 1, mirror(post))
    .plate("back", "shield", "hull", 2, box(-0.175, 0.553, 0.175, 0.874, [0.02, 0.02, 0.05, 0.05]))
    .strip("back", "shield-slot", "cyan", 2.6, box(-0.11, 0.655, 0.11, 0.685))
    .plate("leg-front", "leg-front-0", "hull", 4, front)
    .plate("leg-front", "leg-front-1", "hull", 4, mirror(front))
    .strip("stretcher", "light-bar-0", "cyan", 4.5, node)
    .strip("stretcher", "light-bar-1", "cyan", 4.5, mirror(node))
    .plate("seat", "seat", "hull-lift", 5, both([[0.18, 0.4], [0.215, 0.435], [0.215, 0.467]]))
    .strip("seat", "seat-light", "magenta", 5.2, box(-0.15, 0.408, 0.15, 0.43));
  const rearFoot: V[] = box(-0.013, 0.172, 0.037, 0.212);
  const frontFoot: V[] = box(0.418, 0.181, 0.468, 0.223);
  const bar: V[] = box(0.105, 0.18, 0.375, 0.21);
  const postPlan: V[] = box(-0.012, 0.175, 0.078, 0.207);
  d.on("plan")
    .plate("leg-rear", "leg-rear-0", "hull", 1, rearFoot)
    .plate("leg-rear", "leg-rear-1", "hull", 1, flip(rearFoot))
    .plate("leg-front", "leg-front-0", "hull", 1, frontFoot)
    .plate("leg-front", "leg-front-1", "hull", 1, flip(frontFoot))
    .strip("stretcher", "light-bar-0", "cyan", 1.5, bar)
    .strip("stretcher", "light-bar-1", "cyan", 1.5, flip(bar))
    .plate("seat", "seat", "hull-lift", 3, SEAT)
    .strip("seat", "seat-light", "magenta", 3.3, box(0.44, -0.14, 0.462, 0.14))
    .plate("back", "back-post-0", "hull-deep", 4, postPlan)
    .plate("back", "back-post-1", "hull-deep", 4, flip(postPlan))
    .plate("back", "shield", "hull", 5, box(-0.013, -0.175, 0.074, 0.175, [0.02, 0, 0, 0.02]));
  d.write({
    essence: { en: "The plate chair at panel level: four navy strut plates, the chamfered seat slab with its magenta edge light, one back shield on dark posts whose cyan slot is the former gap between the two shield plates, and the two cyan light bars hovering between the legs.", de: "Der Plattenstuhl auf Paneelebene: vier marineblaue Strebenplatten, die gefaste Sitzplatte mit magentafarbenem Kantenlicht, ein Rückenschild auf dunklen Pfosten, dessen cyanfarbener Schlitz die frühere Fuge zwischen den beiden Schildplatten ist, und die zwei cyanfarbenen Lichtbalken, die zwischen den Beinen schweben." },
    proportions: { en: "Seat height 0.467 m, total height 0.875 m, depth 0.488 m, width 0.446 m; leg plates 50 mm (0.5 mm on paper), posts 32 mm, light bars and slot 30 mm.", de: "Sitzhöhe 0,467 m, Gesamthöhe 0,875 m, Tiefe 0,488 m, Breite 0,446 m; Beinplatten 50 mm (0,5 mm auf dem Papier), Pfosten 32 mm, Lichtbalken und Schlitz 30 mm." },
    simplified: { en: "The split shield is one plate with a lit slot; light bars, slot and edge light are widened to 0.2–0.3 mm on paper.", de: "Das geteilte Schild ist eine Platte mit Lichtschlitz; Lichtbalken, Schlitz und Kantenlicht sind auf 0,2–0,3 mm Papierbreite verbreitert." },
    omitted: { en: "The cyan seam of the seat pad, the seam of the shield, the light on the shield's top edge.", de: "Die cyanfarbene Fuge des Sitzpolsters, die Fuge des Schilds, das Licht auf der Schildoberkante." },
  });

  const m = new Model(FOLDER, 100, MATERIALS);
  for (const [side, s] of [["l", 1], ["r", -1]] as const) {
    m.side("leg-rear", `leg-rear-${side}`, "hull", [[-0.013, 0], [0.037, 0], [0.0958, 0.42], [0.0458, 0.42]], s * 0.172, s * 0.212)
      .strut("leg-front", `leg-front-${side}`, "hull", [0.443, 0.0015, s * 0.202], [0.4265, 0.42, s * 0.1835], box(-0.025, -0.021, 0.025, 0.021, 0.008))
      .block("stretcher", `light-bar-${side}`, "cyan", [0.105, 0.135, s * 0.18], [0.375, 0.165, s * 0.21])
      .side("back", `back-post-${side}`, "hull-deep", [[0.046, 0.425], [0.078, 0.429], [0.018, 0.875], [-0.012, 0.872]], s * 0.175, s * 0.207);
  }
  m.plan("seat", "seat-pan", "hull-lift", SEAT, 0.4, 0.435, { taper: [0.84, 1] })
    .plan("seat", "seat-light", "magenta", [[0.024, -0.187], [0.058, -0.221], [0.427, -0.221], [0.481, -0.167], [0.481, 0.167], [0.427, 0.221], [0.058, 0.221], [0.024, 0.187]], 0.412, 0.438)
    .plan("seat", "seat", "hull-lift", SEAT, 0.437, 0.467)
    .bound("back", "shield", "hull", "zx", box(-0.175, 0.109, 0.175, 0.433, [0.02, 0.02, 0.05, 0.05]), -0.032, -0.004, { material: "beech-timber" })
    .bound("back", "shield-slot", "cyan", "zx", box(-0.11, 0.212, 0.11, 0.242), -0.036, 0);
  m.write({
    essence: { en: "The plate chair in 13 solids: four navy strut legs, a chamfered seat slab on a magenta edge light over a faceted pan, dark back posts carrying one shield with a cyan light slot, and two cyan light bars hovering where the stretchers were.", de: "Der Plattenstuhl in 13 Körpern: vier marineblaue Strebenbeine, eine gefaste Sitzplatte auf magentafarbenem Kantenlicht über einer facettierten Wanne, dunkle Lehnenpfosten mit einem Schild mit cyanfarbenem Lichtschlitz und zwei cyanfarbene Lichtbalken, die an Stelle der Stege schweben." },
    proportions: { en: "As drawn at 1:100: 0.875 m high, seat 0.445 × 0.43 m at 0.467 m, shield 0.35 m wide.", de: "Wie bei 1:100 gezeichnet: 0,875 m hoch, Sitz 0,445 × 0,43 m auf 0,467 m, Schild 0,35 m breit." },
    simplified: { en: "Seat and pad are one slab; the shield is one flat plate with the slot standing 4 mm proud on both faces.", de: "Sitz und Polster sind eine Platte; das Schild ist eine ebene Platte, der Schlitz steht beidseitig 4 mm vor." },
    omitted: { en: "Seat pad and its seam, shield seam, top light of the shield.", de: "Sitzpolster samt Fuge, Schildfuge, Oberkantenlicht des Schilds." },
  });
}

function module(): void {
  const d = new Drawing(FOLDER, 200, { body: 0.08, detail: 0.06 });
  d.on("elevation")
    .plate("leg-rear", "leg-rear", "hull", 2, [[-0.013, 0], [0.037, 0], [0.093, 0.4], [0.043, 0.4]])
    .plate("leg-front", "leg-front", "hull", 2, [[0.418, 0], [0.468, 0], [0.452, 0.4], [0.402, 0.4]])
    .strip("stretcher", "light-bar", "cyan", 2.5, box(0.105, 0.135, 0.375, 0.165))
    .plate("back", "back", "hull", 3, [[0.054, 0.454], [0.103, 0.461], [0.044, 0.88], [-0.005, 0.873]])
    .plate("seat", "seat", "hull-deep", 4, [[0.03, 0.435], [0.065, 0.4], [0.44, 0.4], [0.475, 0.435], [0.475, 0.467], [0.03, 0.455]])
    .strip("seat", "seat-light", "magenta", 4.2, box(0.04, 0.415, 0.465, 0.445));
  const front: V[] = [[0.181, 0], [0.223, 0], [0.205, 0.4], [0.163, 0.4]];
  const post: V[] = box(0.16, 0.455, 0.21, 0.575);
  const rear: V[] = box(0.172, 0, 0.212, 0.42);
  d.on("front")
    .plate("leg-rear", "leg-rear-0", "hull", 0.5, rear)
    .plate("leg-rear", "leg-rear-1", "hull", 0.5, mirror(rear))
    .plate("back", "back-post-0", "hull", 1, post)
    .plate("back", "back-post-1", "hull", 1, mirror(post))
    .plate("back", "shield", "hull", 2, box(-0.19, 0.555, 0.19, 0.878, [0, 0, 0.05, 0.05]))
    .strip("back", "shield-slot", "cyan", 2.6, box(-0.11, 0.697, 0.11, 0.727))
    .plate("leg-front", "leg-front-0", "hull", 4, front)
    .plate("leg-front", "leg-front-1", "hull", 4, mirror(front))
    .strip("stretcher", "light-bar", "cyan", 4.5, box(-0.03, 0.135, 0.03, 0.165))
    .plate("seat", "seat", "hull-deep", 5, both([[0.18, 0.4], [0.215, 0.435], [0.215, 0.467]]))
    .strip("seat", "seat-light", "magenta", 5.2, box(-0.205, 0.415, 0.205, 0.445));
  const rearFoot: V[] = box(-0.013, 0.165, 0.037, 0.212);
  const frontFoot: V[] = box(0.418, 0.181, 0.468, 0.223);
  d.on("plan")
    .plate("leg-rear", "leg-rear-0", "hull", 1, rearFoot)
    .plate("leg-rear", "leg-rear-1", "hull", 1, flip(rearFoot))
    .plate("leg-front", "leg-front-0", "hull", 1, frontFoot)
    .plate("leg-front", "leg-front-1", "hull", 1, flip(frontFoot))
    .strip("stretcher", "light-bar", "cyan", 1.5, box(0.105, -0.03, 0.375, 0.03))
    .plate("seat", "seat", "hull-deep", 3, SEAT)
    .strip("seat", "seat-light", "magenta", 3.3, box(0.44, -0.15, 0.47, 0.15))
    .plate("back", "shield", "hull", 5, box(-0.005, -0.19, 0.103, 0.19, [0.03, 0, 0, 0.03]));
  d.write({
    essence: { en: "The plate chair at module level: two strut legs a side, a dark seat slab wrapped by a magenta light band, a back of two post stubs under one shield with a cyan slot, and one cyan light bar hovering under the middle of the seat.", de: "Der Plattenstuhl auf Modulebene: je Seite zwei Strebenbeine, eine dunkle Sitzplatte mit umlaufendem magentafarbenem Lichtband, eine Lehne aus zwei Pfostenstummeln unter einem Schild mit cyanfarbenem Schlitz und ein cyanfarbener Lichtbalken, der unter der Sitzmitte schwebt." },
    proportions: { en: "Seat height 0.467 m, total height 0.88 m, depth 0.488 m, width 0.446 m; legs and back 50 mm thick (0.25 mm on paper), lights 30 mm.", de: "Sitzhöhe 0,467 m, Gesamthöhe 0,88 m, Tiefe 0,488 m, Breite 0,446 m; Beine und Lehne 50 mm stark (0,25 mm auf dem Papier), Lichter 30 mm." },
    simplified: { en: "Posts and shield are one 50 mm plate in the side view; two navy steps; the two light bars became one in the middle; the edge light runs round the whole seat.", de: "Pfosten und Schild sind in der Seitenansicht eine 50-mm-Platte; zwei Marinestufen; aus zwei Lichtbalken wurde einer in der Mitte; das Kantenlicht läuft um den ganzen Sitz." },
    omitted: { en: "Seat pan facets, shield seam and top light.", de: "Facetten der Sitzwanne, Schildfuge und Oberkantenlicht." },
  });

  const m = new Model(FOLDER, 200, MATERIALS);
  for (const [side, s] of [["l", 1], ["r", -1]] as const) {
    m.side("leg-rear", `leg-rear-${side}`, "hull", [[-0.013, 0], [0.037, 0], [0.0958, 0.42], [0.0458, 0.42]], s * 0.165, s * 0.212)
      .strut("leg-front", `leg-front-${side}`, "hull", [0.443, 0.0015, s * 0.202], [0.4265, 0.42, s * 0.1835], box(-0.025, -0.021, 0.025, 0.021, 0.008))
      .bound("back", `back-post-${side}`, "hull", "xy", box(0, -0.045, 0.13, 0.005), Math.min(s * 0.16, s * 0.21), Math.max(s * 0.16, s * 0.21));
  }
  m.block("stretcher", "light-bar", "cyan", [0.105, 0.135, -0.03], [0.375, 0.165, 0.03])
    .plan("seat", "seat-pan", "hull-deep", SEAT, 0.4, 0.42, { taper: [0.84, 1], material: "beech-timber" })
    .plan("seat", "seat-light", "magenta", [[0.027, -0.186], [0.059, -0.218], [0.426, -0.218], [0.478, -0.166], [0.478, 0.166], [0.426, 0.218], [0.059, 0.218], [0.027, 0.186]], 0.415, 0.445)
    .plan("seat", "seat", "hull-deep", SEAT, 0.44, 0.467, { material: "beech-timber" })
    .bound("back", "shield", "hull", "zx", box(-0.19, 0.109, 0.19, 0.433, [0, 0, 0.05, 0.05]), -0.045, 0.005, { material: "beech-timber" })
    .bound("back", "shield-slot", "cyan", "zx", box(-0.11, 0.255, 0.11, 0.285), -0.05, 0.01);
  m.write({
    essence: { en: "The plate chair in 12 solids: four strut legs, a seat slab over a magenta light band, two post stubs carrying one shield with a cyan slot, and one cyan light bar hovering under the seat.", de: "Der Plattenstuhl in 12 Körpern: vier Strebenbeine, eine Sitzplatte über magentafarbenem Lichtband, zwei Pfostenstummel mit einem Schild mit cyanfarbenem Schlitz und ein cyanfarbener Lichtbalken, der unter dem Sitz schwebt." },
    proportions: { en: "As drawn at 1:200: 0.88 m high, seat 0.445 × 0.43 m, back 50 mm thick.", de: "Wie bei 1:200 gezeichnet: 0,88 m hoch, Sitz 0,445 × 0,43 m, Lehne 50 mm stark." },
    simplified: { en: "The back is a flat plate in the plane of the back bone; the light band is a full plate between pan and slab.", de: "Die Lehne ist eine ebene Platte in der Ebene des Lehnenknochens; das Lichtband ist eine volle Platte zwischen Wanne und Sitzplatte." },
    omitted: { en: "Second light bar, shield seam, seat pad.", de: "Zweiter Lichtbalken, Schildfuge, Sitzpolster." },
  });
}

function glyph(): void {
  const d = new Drawing(FOLDER, 500, { body: 0.07, detail: 0.05 });
  d.on("elevation")
    .plate("leg-rear", "leg-rear", "hull", 2, [[-0.013, 0], [0.1, 0], [0.15, 0.39], [0.04, 0.39]])
    .plate("leg-front", "leg-front", "hull", 2, [[0.36, 0], [0.475, 0], [0.46, 0.39], [0.35, 0.39]])
    .plate("back", "back", "hull", 3, [[0.045, 0.463], [0.146, 0.477], [0.089, 0.886], [-0.012, 0.872]])
    .plate("seat", "seat", "cyan", 4, [[0.03, 0.38], [0.475, 0.38], [0.475, 0.467], [0.03, 0.467]]);
  d.on("front")
    .plate("back", "back", "hull", 2, box(-0.205, 0.465, 0.205, 0.88, [0, 0, 0.1, 0.1]))
    .plate("leg-rear", "leg-rear-0", "hull", 1, box(0.09, 0, 0.215, 0.39))
    .plate("leg-rear", "leg-rear-1", "hull", 1, box(-0.215, 0, -0.09, 0.39))
    .plate("leg-front", "leg-front-0", "hull", 4, box(0.09, 0, 0.215, 0.39))
    .plate("leg-front", "leg-front-1", "hull", 4, box(-0.215, 0, -0.09, 0.39))
    .plate("seat", "seat", "cyan", 5, box(-0.215, 0.38, 0.215, 0.467));
  d.on("plan")
    .plate("leg-rear", "leg-rear-0", "hull", 1, box(-0.013, 0.09, 0.1, 0.215))
    .plate("leg-rear", "leg-rear-1", "hull", 1, box(-0.013, -0.215, 0.1, -0.09))
    .plate("leg-front", "leg-front-0", "hull", 1, box(0.36, 0.09, 0.475, 0.215))
    .plate("leg-front", "leg-front-1", "hull", 1, box(0.36, -0.215, 0.475, -0.09))
    .plate("seat", "seat", "cyan", 3, [[0.03, -0.215], [0.375, -0.215], [0.475, -0.115], [0.475, 0.115], [0.375, 0.215], [0.03, 0.215]])
    .plate("back", "back", "hull", 5, box(-0.012, -0.205, 0.146, 0.205));
  d.write({
    essence: { en: "The plate chair as a glyph: two navy leg plates, a glowing cyan seat slab between them and a leaning navy back plate with chamfered shoulders.", de: "Der Plattenstuhl als Zeichen: zwei marineblaue Beinplatten, dazwischen eine leuchtende cyanfarbene Sitzplatte und eine geneigte marineblaue Lehnenplatte mit gefasten Schultern." },
    proportions: { en: "Height 0.88 m, depth 0.49 m, width 0.43 m; legs 115 mm and back 100 mm thick (0.2 mm on paper), seat 87 mm.", de: "Höhe 0,88 m, Tiefe 0,49 m, Breite 0,43 m; Beine 115 mm und Lehne 100 mm stark (0,2 mm auf dem Papier), Sitz 87 mm." },
    simplified: { en: "Posts, shield and slot are one back plate; the seat slab itself is the light; the legs of one side are one plate each.", de: "Pfosten, Schild und Schlitz sind eine Lehnenplatte; die Sitzplatte selbst ist das Licht; die Beine einer Seite sind je eine Platte." },
    omitted: { en: "Light bar, magenta edge light, open back.", de: "Lichtbalken, magentafarbenes Kantenlicht, offene Lehne." },
  });

  const m = new Model(FOLDER, 500, MATERIALS);
  for (const [side, s] of [["l", 1], ["r", -1]] as const) {
    m.side("leg-rear", `leg-rear-${side}`, "hull", [[-0.013, 0], [0.1, 0], [0.15, 0.39], [0.04, 0.39]], s * 0.09, s * 0.215)
      .side("leg-front", `leg-front-${side}`, "hull", [[0.36, 0], [0.475, 0], [0.46, 0.39], [0.35, 0.39]], s * 0.09, s * 0.215);
  }
  m.plan("seat", "seat", "cyan", [[0.03, -0.215], [0.375, -0.215], [0.475, -0.115], [0.475, 0.115], [0.375, 0.215], [0.03, 0.215]], 0.38, 0.467, { material: "beech-timber", role: "body" })
    .bound("back", "back", "hull", "zx", box(-0.205, 0.02, 0.205, 0.433, [0, 0, 0.1, 0.1]), -0.09, 0.012, { material: "beech-timber" });
  m.write({
    essence: { en: "The plate chair in six solids: four leg plates, a glowing cyan seat slab and a leaning back plate with chamfered shoulders.", de: "Der Plattenstuhl in sechs Körpern: vier Beinplatten, eine leuchtende cyanfarbene Sitzplatte und eine geneigte Lehnenplatte mit gefasten Schultern." },
    proportions: { en: "As drawn at 1:500: 0.88 m high, 0.49 m deep, 0.43 m wide.", de: "Wie bei 1:500 gezeichnet: 0,88 m hoch, 0,49 m tief, 0,43 m breit." },
    simplified: { en: "Every part is one extrude; the seat is level.", de: "Jedes Teil ist ein Extrusionskörper; der Sitz ist waagrecht." },
    omitted: { en: "Light bar, edge light, posts, slot.", de: "Lichtbalken, Kantenlicht, Pfosten, Schlitz." },
  });
}

/** 🪑️ Writes the scales asked for. */
export function cafeChair(scales: readonly Scale[]): void {
  if (scales.includes(100)) panel();
  if (scales.includes(200)) module();
  if (scales.includes(500)) glyph();
}
