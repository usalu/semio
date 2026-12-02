/** 🧍️ The standing adult, futuristic, at 1:100, 1:200 and 1:500: the plated exo-suit of the approval set, generalised by hand per scale (panel, module, glyph).
 * @see ../🎚️futuristic-scale-rules.md
 */
import { Drawing, Model, both, box, flip, mirror, octagon, sides } from "./🧰️board.ts";
import type { Scale, V } from "./🧰️board.ts";

const FOLDER = "👤️humans/standing-adult";
const MATERIALS = { "hull-deep": "fleece-sweatshirt", hull: "fleece-sweatshirt", "hull-lift": "fleece-sweatshirt", holo: "cotton-underwear", cyan: "cotton-underwear", magenta: "cotton-underwear" };
const LEG = { material: "denim" }, SHOE = { material: "canvas-sneaker" }, HEAD = { material: "hair" }, HAND = { material: "skin" };
const SIDES = [["l", 1], ["r", -1]] as const;
const about = (bone: string) => ({ kind: "revolved", axisBone: bone, axis: "u", axisX: 0, axisZ: 0, mirror: true });
const sweep = (sign: number, z0: number, z1: number) => ({ kind: "extruded", sweep: "w", z0: Math.min(sign * z0, sign * z1), z1: Math.max(sign * z0, sign * z1) });
const span = (s: number, a: number, b: number): [number, number] => (s > 0 ? [a, b] : [-b, -a]);
type Each = (name: string, bone: string, swatch: string, z: number, points: readonly V[], kind?: "plate" | "strip") => void;
const pairs = (d: Drawing, turn: (points: readonly V[]) => V[]): Each => (name, bone, swatch, z, points, kind = "plate") => {
  d[kind](`${bone}-l`, `${name}-l`, swatch, z, points);
  d[kind](`${bone}-r`, `${name}-r`, swatch, z, turn(points));
};

const ARM_100: V[] = [[0.066, 0], [0.066, 0.05], [0.288, 0.045], [0.303, 0.03], [0.303, 0]];
const PAULDRON_100: V[] = [[-0.034, 0], [-0.034, 0.04], [-0.012, 0.062], [0.058, 0.062], [0.08, 0.04], [0.08, 0]];
const GAUNTLET_100: V[] = [[-0.03, 0], [-0.03, 0.036], [0.016, 0.05], [0.084, 0.05], [0.224, 0.04], [0.239, 0.03], [0.239, 0]];
const HAND_100: V[] = [[-0.008, -0.035], [-0.008, 0.035], [0.057, 0.039], [0.095, 0.036], [0.175, 0.012], [0.175, -0.022], [0.095, -0.036]];

/** 💪️ The arms at panel level, the same solids in every view: pauldron, arm shell, gauntlet with its light band, and one hand wedge. */
function arms100(d: Drawing, z: { readonly l: number; readonly r: number }, depth: boolean, pauldron?: number): void {
  for (const [side, sign] of SIDES) {
    const far = depth && side === "l";
    const plate = far ? "hull-deep" : "hull", lift = far ? "hull" : "hull-lift";
    const at = z[side];
    d.solid(`arm-${side}`, `arm-${side}`, plate, at, ARM_100, about(`arm-${side}`))
      .solid(`hand-${side}`, `hand-${side}`, "hull-deep", at + 0.05, HAND_100, sweep(sign, 0.133, 0.171))
      .solid(`forearm-${side}`, `gauntlet-${side}`, lift, at + 0.1, GAUNTLET_100, about(`forearm-${side}`))
      .solid(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", at + 0.2, [[0.1, 0], [0.1, 0.0495], [0.13, 0.0475], [0.13, 0]], about(`forearm-${side}`), "detail")
      .solid(`arm-${side}`, `pauldron-${side}`, lift, pauldron ?? at + 0.3, PAULDRON_100, about(`arm-${side}`));
  }
}

function panel(): void {
  const d = new Drawing(FOLDER, 100, { body: 0.11, detail: 0.08 });
  d.on("elevation");
  arms100(d, { l: 1, r: 6 }, true);
  for (const [side, far] of [["l", true], ["r", false]] as const) {
    const leg = far ? 2 : 5;
    const plate = far ? "hull-deep" : "hull";
    d.plate(`thigh-${side}`, `thigh-${side}`, plate, leg, [[-0.085, 0.93], [0.07, 0.93], [0.088, 0.9], [0.062, 0.535], [0.045, 0.52], [-0.05, 0.52], [-0.065, 0.535], [-0.094, 0.88]])
      .plate(`shank-${side}`, `knee-joint-${side}`, "hull-deep", leg - 0.2, box(-0.05, 0.455, 0.045, 0.535))
      .plate(`shank-${side}`, `shank-${side}`, plate, leg + 0.1, [[-0.055, 0.475], [0.022, 0.475], [0.022, 0.545], [0.06, 0.525], [0.066, 0.475], [0.056, 0.42], [0.04, 0.11], [0.025, 0.095], [-0.045, 0.095], [-0.06, 0.11], [-0.08, 0.36], [-0.07, 0.44]])
      .strip(`shank-${side}`, `shank-light-${side}`, "cyan", leg + 0.3, [[-0.024, 0.4], [0.004, 0.4], [0, 0.16], [-0.02, 0.16]])
      .plate(`foot-${side}`, `boot-${side}`, "hull-deep", leg + 0.4, [[-0.064, 0], [0.15, 0], [0.15, 0.04], [0.07, 0.1], [-0.05, 0.1], [-0.064, 0.085]])
      .plate(`toe-${side}`, `toe-${side}`, "hull-deep", leg + 0.45, [[0.15, 0], [0.213, 0], [0.213, 0.03], [0.15, 0.04]]);
  }
  d.plate("pelvis", "pelvis", "hull-deep", 3, box(-0.118, 0.85, 0.1, 0.995, 0.03))
    .plate("lumbar", "abdomen", "hull", 3.2, [[-0.115, 1.003], [0.095, 1.003], [0.108, 1.162], [-0.128, 1.162]])
    .plate("neck", "neck", "hull-deep", 3.3, [[-0.055, 1.45], [0.03, 1.45], [0.055, 1.56], [-0.03, 1.56]])
    .plate("torso", "chest", "hull-lift", 3.5, [[-0.13, 1.178], [0.108, 1.178], [0.126, 1.23], [0.126, 1.39], [0.09, 1.455], [-0.06, 1.47], [-0.12, 1.44], [-0.154, 1.38], [-0.154, 1.25]])
    .strip("torso", "chest-light", "magenta", 3.7, box(0.086, 1.3, 0.13, 1.345))
    .strip("torso", "spine-light", "cyan", 3.7, box(-0.158, 1.26, -0.132, 1.38))
    .seam("torso", "chest-seam", "cyan", 3.6, [[-0.1, 1.44], [-0.03, 1.36], [-0.03, 1.2]])
    .plate("head", "helmet", "hull-lift", 4, [[-0.03, 1.5], [0.095, 1.5], [0.139, 1.545], [0.139, 1.63], [0.118, 1.675], [0.07, 1.719], [-0.035, 1.719], [-0.083, 1.67], [-0.083, 1.56]])
    .strip("head", "visor", "cyan", 4.2, [[0.035, 1.598], [0.139, 1.582], [0.139, 1.632], [0.118, 1.662], [0.05, 1.662]])
    .pane("torso", "companion", "holo", 7, octagon(-0.118, 1.61, 0.032), null);

  d.on("front");
  const each = pairs(d, mirror);
  each("thigh", "thigh", "hull", 2, [[0.02, 0.93], [0.165, 0.93], [0.176, 0.88], [0.145, 0.535], [0.13, 0.52], [0.045, 0.52], [0.03, 0.535], [0.012, 0.8]]);
  each("knee-joint", "shank", "hull-deep", 1.8, box(0.045, 0.455, 0.13, 0.535));
  each("shank", "shank", "hull", 2.1, [[0.04, 0.475], [0.052, 0.54], [0.124, 0.54], [0.138, 0.475], [0.138, 0.4], [0.12, 0.11], [0.108, 0.095], [0.06, 0.095], [0.048, 0.11], [0.034, 0.36]]);
  each("shank-light", "shank", "cyan", 2.3, box(0.074, 0.16, 0.1, 0.4), "strip");
  each("boot", "foot", "hull-deep", 2.4, [[0.037, 0], [0.137, 0], [0.137, 0.05], [0.115, 0.1], [0.055, 0.1], [0.037, 0.06]]);
  each("toe", "toe", "hull-deep", 2.5, box(0.045, 0, 0.13, 0.042));
  d.plate("pelvis", "pelvis", "hull-deep", 1, both([[0.06, 0.835], [0.14, 0.9], [0.145, 0.995]]))
    .plate("lumbar", "abdomen", "hull", 3, both([[0.122, 1.003], [0.135, 1.162]]))
    .plate("neck", "neck", "hull-deep", 3.1, box(-0.045, 1.45, 0.045, 1.56))
    .plate("torso", "chest", "hull-lift", 3.5, both([[0.14, 1.178], [0.155, 1.25], [0.155, 1.41], [0.125, 1.46], [0.07, 1.49]]))
    .strip("torso", "chest-light", "magenta", 3.7, [[-0.062, 1.37], [0, 1.324], [0.062, 1.37], [0.062, 1.4], [0, 1.354], [-0.062, 1.4]])
    .seam("torso", "chest-seam-l", "cyan", 3.6, [[0.125, 1.393], [0.085, 1.33], [0.085, 1.19]])
    .seam("torso", "chest-seam-r", "cyan", 3.6, [[-0.125, 1.393], [-0.085, 1.33], [-0.085, 1.19]])
    .plate("head", "helmet", "hull-lift", 6, both([[0.045, 1.5], [0.079, 1.55], [0.079, 1.66], [0.045, 1.719]]))
    .strip("head", "visor", "cyan", 6.2, both([[0, 1.572], [0.079, 1.596], [0.079, 1.636], [0.058, 1.662]]))
    .pane("torso", "companion", "holo", 7, octagon(0.172, 1.61, 0.032), null);
  arms100(d, { l: 4, r: 4 }, false);

  d.on("plan");
  const pair = pairs(d, flip);
  pair("boot", "foot", "hull-deep", 1, [[-0.064, 0.05], [-0.05, 0.037], [0.15, 0.037], [0.15, 0.135], [-0.05, 0.135], [-0.064, 0.12]]);
  pair("toe", "toe", "hull-deep", 1.1, [[0.15, 0.04], [0.195, 0.04], [0.213, 0.058], [0.213, 0.115], [0.195, 0.132], [0.15, 0.132]]);
  pair("shank", "shank", "hull", 1.5, box(-0.056, 0.034, 0.05, 0.138, 0.02));
  pair("thigh", "thigh", "hull", 2, box(-0.094, 0.012, 0.073, 0.176, 0.03));
  arms100(d, { l: 2.4, r: 2.4 }, false, 5);
  d.plate("pelvis", "pelvis", "hull-deep", 3.5, sides([[0.1, 0.1], [0.06, 0.145], [-0.09, 0.145], [-0.118, 0.11]]))
    .plate("torso", "chest", "hull-lift", 4, sides([[0.126, 0.1], [0.09, 0.155], [-0.11, 0.155], [-0.154, 0.11]]))
    .plate("torso", "pack", "hull", 4.2, sides([[-0.085, 0.095], [-0.154, 0.095]]))
    .strip("torso", "spine-light", "cyan", 4.4, box(-0.158, -0.03, -0.128, 0.03))
    .strip("torso", "chest-light", "magenta", 4.4, box(0.1, -0.05, 0.13, 0.05))
    .plate("neck", "neck", "hull-deep", 4.6, box(-0.055, -0.05, 0.055, 0.05, 0.02))
    .plate("head", "helmet", "hull-lift", 6, sides([[0.139, 0.045], [0.105, 0.079], [-0.04, 0.079], [-0.083, 0.04]]))
    .strip("head", "visor", "cyan", 6.2, [[0.139, -0.045], [0.139, 0.045], [0.105, 0.079], [0.08, 0.079], [0.107, 0.04], [0.107, -0.04], [0.08, -0.079], [0.105, -0.079]])
    .pane("torso", "companion", "holo", 7, octagon(-0.118, 0.172, 0.032), null);
  d.write({
    essence: { en: "The exo-suit at panel level: one shell per limb segment with open knee and waist joints, a pauldron on each arm shell, gauntlets with a cyan band and a hand wedge, pelvis, one abdomen plate, a V-shaped chest shell with the magenta chevron, cyan seam and spine light, a chamfered helmet whose face is the cyan visor, shin lights, boots, and the companion shard hovering at the left shoulder.", de: "Der Exo-Anzug auf Paneelebene: je Gliedabschnitt eine Schale mit offenen Knie- und Taillengelenken, eine Schulterplatte auf jeder Armschale, Stulpen mit cyanfarbenem Band und Handkeil, Becken, eine Bauchplatte, eine V-förmige Brustschale mit magentafarbenem Winkel, cyanfarbener Fuge und Rückenlicht, ein gefaster Helm, dessen Gesicht das cyanfarbene Visier ist, Schienbeinlichter, Stiefel und die Begleitscherbe, die an der linken Schulter schwebt." },
    proportions: { en: "1.72 m tall, 0.50 m across the hands, 0.31 m deep; head 0.22 m: the measured adult, nothing exaggerated.", de: "1,72 m groß, 0,50 m über die Hände, 0,31 m tief; Kopf 0,22 m: der gemessene Erwachsene, nichts überzeichnet." },
    simplified: { en: "Knee cap and shin are one plate, the two abdomen rings one, upper arm and cuff one, elbow pin and gauntlet one; palm, thumb and fingers are one wedge on the hand bone; lights are 26–30 mm wide (0.3 mm on paper).", de: "Kniekappe und Schienbein sind eine Platte, die zwei Bauchringe eine, Oberarm und Manschette eine, Ellbogenbolzen und Stulpe eine; Handfläche, Daumen und Finger sind ein Keil auf dem Handknochen; Lichter sind 26–30 mm breit (0,3 mm auf dem Papier)." },
    omitted: { en: "Magenta soles, buckle, comm nodes and the eye of the shard; helmet seam; separate fingers.", de: "Magentafarbene Sohlen, Schnalle, Funkknoten und das Auge der Scherbe; Helmfuge; einzelne Finger." },
  });

  const m = new Model(FOLDER, 100, MATERIALS);
  for (const [side, s] of SIDES) {
    m.strut(`thigh-${side}`, `thigh-${side}`, "hull", [-0.003, 0.935, s * 0.0925], [-0.001, 0.52, s * 0.0875], box(-0.089, -0.0725, 0.089, 0.0725, 0.03), { ...LEG, taper: [1, 0.68] })
      .side(`shank-${side}`, `knee-joint-${side}`, "hull-deep", octagon(-0.002, 0.495, 0.042), s * 0.05, s * 0.126, LEG)
      .side(`shank-${side}`, `shank-${side}`, "hull", [[-0.055, 0.475], [0.022, 0.475], [0.022, 0.545], [0.06, 0.525], [0.066, 0.475], [0.056, 0.42], [0.04, 0.11], [0.025, 0.095], [-0.045, 0.095], [-0.06, 0.11], [-0.08, 0.36], [-0.07, 0.44]], s * 0.044, s * 0.132, LEG)
      .block(`shank-${side}`, `shank-light-${side}`, "cyan", [-0.024, 0.16, s * 0.126], [0.002, 0.4, s * 0.14], LEG)
      .side(`shank-${side}`, `shin-light-${side}`, "cyan", [[0.048, 0.4], [0.062, 0.4], [0.049, 0.16], [0.035, 0.16]], s * 0.074, s * 0.1, LEG)
      .side(`foot-${side}`, `boot-${side}`, "hull-deep", [[-0.064, 0], [0.155, 0], [0.155, 0.04], [0.07, 0.1], [-0.05, 0.1], [-0.064, 0.085]], s * 0.037, s * 0.137, SHOE)
      .side(`toe-${side}`, `toe-${side}`, "hull-deep", [[0.145, 0], [0.213, 0], [0.213, 0.03], [0.145, 0.042]], s * 0.045, s * 0.13, SHOE)
      .bound(`arm-${side}`, `pauldron-${side}`, "hull-lift", "yz", octagon(0, 0, 0.062), -0.034, 0.08)
      .bound(`arm-${side}`, `arm-${side}`, "hull", "yz", octagon(0, 0, 0.05), 0.066, 0.303, { taper: [1, 0.85] })
      .bound(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", "yz", octagon(0, 0, 0.05), -0.03, 0.239, { taper: [1, 0.76] })
      .bound(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", "yz", octagon(0, 0, 0.053), 0.1, 0.13)
      .bound(`hand-${side}`, `hand-${side}`, "hull-deep", "xy", HAND_100, ...span(s, -0.02, 0.018), HAND)
      .front("torso", `chest-seam-${side}`, "cyan", [[s * 0.083, 1.19], [s * 0.097, 1.19], [s * 0.097, 1.326], [s * 0.131, 1.388], [s * 0.119, 1.397], [s * 0.083, 1.334]], 0.115, 0.134);
  }
  const helmet: V[] = [[-0.03, 1.5], [0.095, 1.5], [0.139, 1.545], [0.139, 1.63], [0.118, 1.675], [0.07, 1.719], [-0.035, 1.719], [-0.083, 1.67], [-0.083, 1.56]];
  m.front("pelvis", "pelvis", "hull-deep", both([[0.06, 0.835], [0.14, 0.9], [0.145, 0.995]]), -0.118, 0.1, LEG)
    .plan("lumbar", "abdomen", "hull", box(-0.12, -0.13, 0.1, 0.13, 0.04), 0.99, 1.19)
    .front("torso", "chest", "hull-lift", both([[0.14, 1.178], [0.155, 1.25], [0.155, 1.41], [0.125, 1.46], [0.07, 1.49]]), -0.115, 0.126)
    .front("torso", "chest-light", "magenta", [[-0.062, 1.37], [0, 1.324], [0.062, 1.37], [0.062, 1.4], [0, 1.354], [-0.062, 1.4]], 0.115, 0.136)
    .front("torso", "pack", "hull", box(-0.095, 1.24, 0.095, 1.43, 0.03), -0.154, -0.11)
    .block("torso", "spine-light", "cyan", [-0.164, 1.26, -0.03], [-0.15, 1.38, 0.03])
    .side("neck", "neck", "hull-deep", [[-0.055, 1.45], [0.03, 1.45], [0.055, 1.56], [-0.03, 1.56]], -0.045, 0.045, HEAD)
    .side("head", "helmet", "hull-lift", helmet, -0.045, 0.045, HEAD)
    .side("head", "helmet-cheek-l", "hull-lift", helmet, 0.045, 0.079, { ...HEAD, taper: [1, 0.62] })
    .side("head", "helmet-cheek-r", "hull-lift", helmet, -0.079, -0.045, { ...HEAD, taper: [0.62, 1] })
    .plan("head", "visor", "cyan", [[0.145, -0.047], [0.145, 0.047], [0.108, 0.085], [0.06, 0.085], [0.06, 0.062], [0.098, 0.062], [0.12, 0.038], [0.12, -0.038], [0.098, -0.062], [0.06, -0.062], [0.06, -0.085], [0.108, -0.085]], 1.59, 1.652, { material: "skin" })
    .plan("torso", "companion-crown", "holo", octagon(-0.118, 0.172, 0.032), 1.61, 1.644, { role: "body", taper: [1, 0.3] })
    .plan("torso", "companion-keel", "holo", octagon(-0.118, 0.172, 0.032), 1.576, 1.61, { role: "body", taper: [0.3, 1] });
  m.write({
    essence: { en: "The exo-suit in 39 rigid shells with open joints: tapered thigh shells, knee pins, shin plates with cyan light strips at the side and the front, boots, octagonal pauldrons on arm shells, gauntlets with a cyan band, hand wedges, pelvis, one abdomen ring, a V-shaped chest shell with cyan seams and the magenta chevron, back pack with spine light, a helmet chamfered in all three views with a wrap-around cyan visor, and the companion shard hovering at the left shoulder.", de: "Der Exo-Anzug in 39 starren Schalen mit offenen Gelenken: verjüngte Oberschenkelschalen, Kniebolzen, Schienbeinplatten mit cyanfarbenen Lichtstreifen seitlich und vorn, Stiefel, achteckige Schulterplatten auf Armschalen, Stulpen mit cyanfarbenem Band, Handkeile, Becken, ein Bauchring, eine V-förmige Brustschale mit cyanfarbenen Fugen und magentafarbenem Winkel, Rückenmodul mit Rückenlicht, ein in allen drei Ansichten gefaster Helm mit umlaufendem cyanfarbenem Visier und die Begleitscherbe, die an der linken Schulter schwebt." },
    proportions: { en: "As drawn at 1:100: 1.72 m tall, 0.50 m across the hands, 0.31 m deep.", de: "Wie bei 1:100 gezeichnet: 1,72 m groß, 0,50 m über die Hände, 0,31 m tief." },
    simplified: { en: "One octagonal extrude per arm shell, pauldron and gauntlet; the hand is one wedge; the abdomen is one ring; the chest shell carries no separate breast plate.", de: "Je Armschale, Schulterplatte und Stulpe ein achteckiger Extrusionskörper; die Hand ist ein Keil; der Bauch ist ein Ring; die Brustschale trägt keine eigene Brustplatte." },
    omitted: { en: "Soles, buckle, comm nodes, crest, shard eye, waist seam, thigh plates, separate fingers.", de: "Sohlen, Schnalle, Funkknoten, Kamm, Scherbenauge, Taillenfuge, Oberschenkelplatten, einzelne Finger." },
  });
}

const ARM_200: V[] = [[-0.03, 0], [-0.03, 0.04], [-0.008, 0.062], [0.05, 0.062], [0.08, 0.048], [0.303, 0.04], [0.303, 0]];
const FOREARM_200: V[] = [[0, 0], [0, 0.046], [0.24, 0.038], [0.24, 0]];
const HAND_200: V[] = [[0, -0.035], [0, 0.035], [0.17, 0.02], [0.17, -0.03]];
const TRUNK_200: V[] = [[-0.12, 1], [0.1, 1], [0.126, 1.23], [0.126, 1.39], [0.09, 1.455], [-0.06, 1.47], [-0.12, 1.44], [-0.154, 1.38], [-0.154, 1.25]];
const HELMET_200: V[] = [[-0.03, 1.5], [0.095, 1.5], [0.139, 1.545], [0.139, 1.63], [0.07, 1.719], [-0.035, 1.719], [-0.083, 1.67], [-0.083, 1.56]];
const NECK: V[] = [[-0.055, 1.45], [0.03, 1.45], [0.055, 1.56], [-0.03, 1.56]];

/** 💪️ The arms at module level: one shell per bone and the cyan gauntlet band. */
function arms200(d: Drawing, z: { readonly l: number; readonly r: number }, depth: boolean): void {
  for (const [side, sign] of SIDES) {
    const plate = depth && side === "l" ? "hull-deep" : "hull";
    const at = z[side];
    d.solid(`hand-${side}`, `hand-${side}`, "hull-deep", at, HAND_200, sweep(sign, 0.133, 0.171))
      .solid(`forearm-${side}`, `forearm-${side}`, plate, at + 0.1, FOREARM_200, about(`forearm-${side}`))
      .solid(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", at + 0.2, [[0.1, 0], [0.1, 0.0455], [0.14, 0.044], [0.14, 0]], about(`forearm-${side}`), "detail")
      .solid(`arm-${side}`, `arm-${side}`, plate, at + 0.3, ARM_200, about(`arm-${side}`));
  }
}

function module(): void {
  const d = new Drawing(FOLDER, 200, { body: 0.09, detail: 0.07 });
  d.on("elevation");
  arms200(d, { l: 1, r: 6 }, true);
  for (const [side, far] of [["l", true], ["r", false]] as const) {
    const leg = far ? 2 : 5;
    const plate = far ? "hull-deep" : "hull";
    d.plate(`thigh-${side}`, `thigh-${side}`, plate, leg, [[-0.09, 0.93], [0.08, 0.93], [0.06, 0.5], [-0.06, 0.5]])
      .plate(`shank-${side}`, `shank-${side}`, plate, leg + 0.1, [[-0.065, 0.5], [0.06, 0.5], [0.04, 0.09], [-0.055, 0.09]])
      .plate(`foot-${side}`, `boot-${side}`, "hull-deep", leg + 0.4, [[-0.064, 0], [0.213, 0], [0.213, 0.035], [0.07, 0.1], [-0.064, 0.1]]);
  }
  d.plate("pelvis", "pelvis", "hull-deep", 3, box(-0.118, 0.835, 0.1, 1))
    .plate("neck", "neck", "hull-deep", 3.3, NECK)
    .plate("torso", "trunk", "hull", 3.5, TRUNK_200)
    .strip("torso", "chest-light", "magenta", 3.7, box(0.1, 1.31, 0.14, 1.37))
    .plate("head", "helmet", "hull-lift", 4, HELMET_200)
    .strip("head", "visor", "cyan", 4.2, box(0.04, 1.59, 0.144, 1.655))
    .pane("torso", "companion", "holo", 7, octagon(-0.125, 1.62, 0.035), null);

  d.on("front");
  const each = pairs(d, mirror);
  each("thigh", "thigh", "hull", 2, box(0.015, 0.5, 0.17, 0.93));
  each("shank", "shank", "hull", 2.1, box(0.04, 0.09, 0.135, 0.5));
  each("boot", "foot", "hull-deep", 2.4, box(0.037, 0, 0.137, 0.1));
  d.plate("pelvis", "pelvis", "hull-deep", 1, both([[0.06, 0.835], [0.14, 0.9], [0.145, 1]]))
    .plate("neck", "neck", "hull-deep", 3.1, box(-0.045, 1.45, 0.045, 1.56))
    .plate("torso", "trunk", "hull", 3.5, box(-0.15, 1, 0.15, 1.47))
    .strip("torso", "chest-light", "magenta", 3.7, octagon(0, 1.34, 0.03))
    .plate("head", "helmet", "hull-lift", 6, box(-0.079, 1.5, 0.079, 1.719))
    .strip("head", "visor", "cyan", 6.2, box(-0.084, 1.59, 0.084, 1.655))
    .pane("torso", "companion", "holo", 7, octagon(0.18, 1.62, 0.035), null);
  arms200(d, { l: 4, r: 4 }, false);

  d.on("plan");
  const pair = pairs(d, flip);
  pair("boot", "foot", "hull-deep", 1, box(-0.064, 0.037, 0.213, 0.137));
  pair("shank", "shank", "hull", 1.5, box(-0.065, 0.04, 0.06, 0.135));
  pair("thigh", "thigh", "hull", 2, box(-0.09, 0.015, 0.08, 0.17));
  arms200(d, { l: 2.4, r: 2.4 }, false);
  d.plate("pelvis", "pelvis", "hull-deep", 3.5, box(-0.118, -0.145, 0.1, 0.145))
    .plate("torso", "trunk", "hull", 4, box(-0.154, -0.15, 0.126, 0.15))
    .strip("torso", "chest-light", "magenta", 4.4, box(0.1, -0.03, 0.14, 0.03))
    .plate("neck", "neck", "hull-deep", 4.6, box(-0.055, -0.045, 0.055, 0.045))
    .plate("head", "helmet", "hull-lift", 6, box(-0.083, -0.079, 0.139, 0.079))
    .strip("head", "visor", "cyan", 6.2, box(0.105, -0.084, 0.144, 0.084))
    .pane("torso", "companion", "holo", 7, octagon(-0.125, 0.18, 0.035), null);
  d.write({
    essence: { en: "The exo-suit at module level: one plate per limb bone, a trunk shell over a dark pelvis, a magenta node on the chest, a chamfered helmet with a cyan visor band, cyan gauntlet bands, boots, and the companion shard still hovering at the shoulder.", de: "Der Exo-Anzug auf Modulebene: je Gliedknochen eine Platte, eine Rumpfschale über dunklem Becken, ein magentafarbener Knoten auf der Brust, ein gefaster Helm mit cyanfarbenem Visierband, cyanfarbene Stulpenbänder, Stiefel und die Begleitscherbe, die weiterhin an der Schulter schwebt." },
    proportions: { en: "1.72 m tall, 0.50 m across the hands, 0.31 m deep; limbs 80–170 mm wide, visor band 65 mm, gauntlet band 40 mm, chest node 60 mm.", de: "1,72 m groß, 0,50 m über die Hände, 0,31 m tief; Glieder 80–170 mm breit, Visierband 65 mm, Stulpenband 40 mm, Brustknoten 60 mm." },
    simplified: { en: "Abdomen and chest are one trunk shell, pauldron and arm one shell, boot and toe one plate; helmet and trunk are chamfered in the side view only; two navy steps, the helmet alone is raised.", de: "Bauch und Brust sind eine Rumpfschale, Schulterplatte und Arm eine Schale, Stiefel und Zehe eine Platte; Helm und Rumpf sind nur in der Seitenansicht gefast; zwei Marinestufen, allein der Helm ist erhaben." },
    omitted: { en: "Knee joints, shin lights, spine light, chest seams, pack, fingers.", de: "Kniegelenke, Schienbeinlichter, Rückenlicht, Brustfugen, Rückenmodul, Finger." },
  });

  const m = new Model(FOLDER, 200, MATERIALS);
  for (const [side, s] of SIDES) {
    m.side(`thigh-${side}`, `thigh-${side}`, "hull", [[-0.09, 0.93], [0.08, 0.93], [0.06, 0.5], [-0.06, 0.5]], s * 0.015, s * 0.17, LEG)
      .side(`shank-${side}`, `shank-${side}`, "hull", [[-0.065, 0.5], [0.06, 0.5], [0.04, 0.09], [-0.055, 0.09]], s * 0.04, s * 0.135, LEG)
      .side(`foot-${side}`, `boot-${side}`, "hull-deep", [[-0.064, 0], [0.213, 0], [0.213, 0.035], [0.07, 0.1], [-0.064, 0.1]], s * 0.037, s * 0.137, SHOE)
      .bound(`arm-${side}`, `pauldron-${side}`, "hull", "yz", octagon(0, 0, 0.062), -0.03, 0.08)
      .bound(`arm-${side}`, `arm-${side}`, "hull", "yz", octagon(0, 0, 0.048), 0.06, 0.303, { taper: [1, 0.83] })
      .bound(`forearm-${side}`, `forearm-${side}`, "hull", "yz", octagon(0, 0, 0.046), 0, 0.24, { taper: [1, 0.83] })
      .bound(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", "yz", octagon(0, 0, 0.05), 0.1, 0.14)
      .bound(`hand-${side}`, `hand-${side}`, "hull-deep", "xy", HAND_200, ...span(s, -0.02, 0.018), HAND);
  }
  m.front("pelvis", "pelvis", "hull-deep", both([[0.06, 0.835], [0.14, 0.9], [0.145, 1]]), -0.118, 0.1, LEG)
    .side("torso", "trunk", "hull", TRUNK_200, -0.15, 0.15)
    .front("torso", "chest-light", "magenta", octagon(0, 1.34, 0.03), 0.1, 0.14)
    .side("neck", "neck", "hull-deep", NECK, -0.045, 0.045, HEAD)
    .side("head", "helmet", "hull-lift", HELMET_200, -0.079, 0.079, HEAD)
    .block("head", "visor", "cyan", [0.04, 1.59, -0.084], [0.144, 1.655, 0.084], { material: "skin" })
    .plan("torso", "companion", "holo", octagon(-0.125, 0.18, 0.035), 1.585, 1.655, { role: "body" });
  m.write({
    essence: { en: "The exo-suit in 23 shells: leg plates, boots, pauldrons on arm shells, forearm shells with a cyan band, hand blocks, pelvis, a trunk shell with a magenta chest node, neck, a helmet with a cyan visor band, and the hovering companion shard.", de: "Der Exo-Anzug in 23 Schalen: Beinplatten, Stiefel, Schulterplatten auf Armschalen, Unterarmschalen mit cyanfarbenem Band, Handblöcke, Becken, eine Rumpfschale mit magentafarbenem Brustknoten, Hals, ein Helm mit cyanfarbenem Visierband und die schwebende Begleitscherbe." },
    proportions: { en: "As drawn at 1:200: 1.72 m tall, 0.50 m across the hands, 0.31 m deep.", de: "Wie bei 1:200 gezeichnet: 1,72 m groß, 0,50 m über die Hände, 0,31 m tief." },
    simplified: { en: "Trunk, helmet and legs are cut in the side view and pushed across; the visor is a band through the helmet standing 5 mm proud; the shard is one octagonal prism.", de: "Rumpf, Helm und Beine sind in der Seitenansicht geschnitten und quer geschoben; das Visier ist ein Band durch den Helm, das 5 mm vorsteht; die Scherbe ist ein achteckiges Prisma." },
    omitted: { en: "Knee joints, lights of shin and spine, seams, pack, fingers.", de: "Kniegelenke, Lichter an Schienbein und Rücken, Fugen, Rückenmodul, Finger." },
  });
}

const ARM_500: V[] = [[-0.03, 0], [-0.03, 0.0625], [0.303, 0.055], [0.303, 0]];
const FOREARM_500: V[] = [[0, 0], [0, 0.055], [0.42, 0.044], [0.42, 0]];
const THIGH_500: V[] = [[-0.09, 0.93], [0.085, 0.93], [0.065, 0.49], [-0.065, 0.49]];
const SHANK_500: V[] = [[-0.07, 0.49], [0.06, 0.49], [0.045, 0.09], [-0.08, 0.09]];
const BOOT_500: V[] = [[-0.09, 0], [0.205, 0], [0.205, 0.04], [0.1, 0.1], [-0.09, 0.1]];
const TRUNK_500: V[] = [[-0.12, 1], [0.1, 1], [0.126, 1.23], [0.126, 1.4], [0.06, 1.48], [-0.1, 1.48], [-0.154, 1.4], [-0.154, 1.25]];
const HELMET_500: V[] = [[-0.03, 1.48], [0.085, 1.48], [0.139, 1.535], [0.139, 1.66], [0.08, 1.719], [-0.03, 1.719], [-0.083, 1.665], [-0.083, 1.535]];

/** 💪️ The arms of the glyph: an arm plate and a forearm plate that takes the hand. */
function arms500(d: Drawing, z: number): void {
  for (const [side] of SIDES) {
    d.solid(`forearm-${side}`, `forearm-${side}`, "hull", z, FOREARM_500, about(`forearm-${side}`))
      .solid(`arm-${side}`, `arm-${side}`, "hull", z + 0.1, ARM_500, about(`arm-${side}`));
  }
}

function glyph(): void {
  const d = new Drawing(FOLDER, 500, { body: 0.04, detail: 0.03 });
  d.on("elevation");
  for (const [side] of SIDES) {
    d.plate(`thigh-${side}`, `thigh-${side}`, "hull", 2, THIGH_500)
      .plate(`shank-${side}`, `shank-${side}`, "hull", 2.1, SHANK_500)
      .plate(`foot-${side}`, `boot-${side}`, "hull-deep", 2.4, BOOT_500);
  }
  d.plate("pelvis", "pelvis", "hull-deep", 3, box(-0.118, 0.835, 0.1, 1))
    .plate("torso", "trunk", "hull", 3.5, TRUNK_500)
    .plate("head", "helmet", "hull-deep", 4, HELMET_500)
    .plate("head", "visor", "cyan", 4.2, box(0.03, 1.575, 0.144, 1.65));
  arms500(d, 5);

  d.on("front");
  const each = pairs(d, mirror);
  each("thigh", "thigh", "hull", 2, box(0.01, 0.49, 0.175, 0.93));
  each("shank", "shank", "hull", 2.1, box(0.025, 0.09, 0.145, 0.49));
  each("boot", "foot", "hull-deep", 2.4, box(0.025, 0, 0.145, 0.1));
  d.plate("pelvis", "pelvis", "hull-deep", 1, both([[0.06, 0.835], [0.15, 0.9], [0.15, 1]]))
    .plate("torso", "trunk", "hull", 3.5, box(-0.155, 1, 0.155, 1.48))
    .plate("head", "helmet", "hull-deep", 6, box(-0.079, 1.48, 0.079, 1.719))
    .plate("head", "visor", "cyan", 6.2, box(-0.084, 1.575, 0.084, 1.65));
  arms500(d, 4);

  d.on("plan");
  const pair = pairs(d, flip);
  pair("boot", "foot", "hull-deep", 1, box(-0.09, 0.025, 0.205, 0.145));
  pair("shank", "shank", "hull", 1.5, box(-0.08, 0.025, 0.06, 0.145));
  pair("thigh", "thigh", "hull", 2, box(-0.09, 0.01, 0.085, 0.175));
  arms500(d, 2.4);
  d.plate("pelvis", "pelvis", "hull-deep", 3.5, box(-0.118, -0.15, 0.1, 0.15))
    .plate("torso", "trunk", "hull", 4, box(-0.154, -0.155, 0.126, 0.155))
    .plate("head", "helmet", "hull-deep", 6, box(-0.083, -0.079, 0.139, 0.079))
    .plate("head", "visor", "cyan", 6.2, box(0.1, -0.084, 0.144, 0.084));
  d.write({
    essence: { en: "The exo-suit as a glyph: a dark chamfered helmet with a cyan visor band over a navy trunk shell, arm plates, two leg plates a side and dark boots.", de: "Der Exo-Anzug als Zeichen: ein dunkler gefaster Helm mit cyanfarbenem Visierband über einer marineblauen Rumpfschale, Armplatten, je Seite zwei Beinplatten und dunkle Stiefel." },
    proportions: { en: "1.72 m tall, 0.50 m across the arms, 0.31 m deep; limbs at least 110 mm wide (0.22 mm on paper), visor band 75 mm; the helmet keeps chamfers of 55 mm.", de: "1,72 m groß, 0,50 m über die Arme, 0,31 m tief; Glieder mindestens 110 mm breit (0,22 mm auf dem Papier), Visierband 75 mm; der Helm behält Fasen von 55 mm." },
    simplified: { en: "Neck merges into helmet and trunk, the hand into the forearm plate, the toe into the boot; near and far limbs share one navy.", de: "Der Hals geht in Helm und Rumpf auf, die Hand in der Unterarmplatte, die Zehe im Stiefel; nahe und ferne Glieder teilen ein Marineblau." },
    omitted: { en: "Magenta chest node, companion shard, gauntlet bands, pauldrons.", de: "Magentafarbener Brustknoten, Begleitscherbe, Stulpenbänder, Schulterplatten." },
  });

  const m = new Model(FOLDER, 500, MATERIALS);
  for (const [side, s] of SIDES) {
    m.side(`thigh-${side}`, `thigh-${side}`, "hull", THIGH_500, s * 0.01, s * 0.175, LEG)
      .side(`shank-${side}`, `shank-${side}`, "hull", SHANK_500, s * 0.025, s * 0.145, LEG)
      .side(`foot-${side}`, `boot-${side}`, "hull-deep", BOOT_500, s * 0.025, s * 0.145, SHOE)
      .bound(`arm-${side}`, `arm-${side}`, "hull", "yz", octagon(0, 0, 0.0625), -0.03, 0.303, { taper: [1, 0.88] })
      .bound(`forearm-${side}`, `forearm-${side}`, "hull", "yz", octagon(0, 0, 0.055), 0, 0.42, { taper: [1, 0.8] });
  }
  m.front("pelvis", "pelvis", "hull-deep", both([[0.06, 0.835], [0.15, 0.9], [0.15, 1]]), -0.118, 0.1, LEG)
    .side("torso", "trunk", "hull", TRUNK_500, -0.155, 0.155)
    .side("head", "helmet", "hull-deep", HELMET_500, -0.079, 0.079, HEAD)
    .block("head", "visor", "cyan", [0.03, 1.575, -0.084], [0.144, 1.65, 0.084], { material: "skin", role: "body" });
  m.write({
    essence: { en: "The exo-suit in 14 plates: leg plates and boots, octagonal arm and forearm plates, pelvis, a trunk shell, and a dark helmet crossed by a cyan visor band.", de: "Der Exo-Anzug in 14 Platten: Beinplatten und Stiefel, achteckige Arm- und Unterarmplatten, Becken, eine Rumpfschale und ein dunkler Helm, den ein cyanfarbenes Visierband quert." },
    proportions: { en: "As drawn at 1:500: 1.72 m tall, 0.50 m across the arms, 0.31 m deep.", de: "Wie bei 1:500 gezeichnet: 1,72 m groß, 0,50 m über die Arme, 0,31 m tief." },
    simplified: { en: "Trunk, helmet and legs are cut in the side view and pushed across; the forearm plate takes the hand.", de: "Rumpf, Helm und Beine sind in der Seitenansicht geschnitten und quer geschoben; die Unterarmplatte nimmt die Hand auf." },
    omitted: { en: "Neck, hands, chest node, shard, bands.", de: "Hals, Hände, Brustknoten, Scherbe, Bänder." },
  });
}

/** 🧍️ Writes the scales asked for. */
export function standingAdult(scales: readonly Scale[]): void {
  if (scales.includes(100)) panel();
  if (scales.includes(200)) module();
  if (scales.includes(500)) glyph();
}
