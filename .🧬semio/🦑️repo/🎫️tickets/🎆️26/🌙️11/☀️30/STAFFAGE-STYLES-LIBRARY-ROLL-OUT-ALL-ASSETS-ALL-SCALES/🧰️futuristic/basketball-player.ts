/** 🏀️ The basketball player, handcrafted futuristic at 1:50, 1:100, 1:200 and 1:500: a tall plated athlete with raised shorts shells over dark thigh cores, knee pads, high-top boots, a stepped chest shell with a magenta chevron, a helmet with a cyan visor under a cyan headband, and the ball as a faceted hologram orb with a cyan belt, the part that leaves the figure. `bun basketball-player.ts` writes the rendition.
 * Every part is one solid on its bone (turned limbs, plates pushed across the trunk), drawn and modelled from the same numbers, because the dribbling stance bends and spreads every joint. Heights are floor heights (the rig is rooted at the hip, 1.047 m up).
 */
import { Atelier, box, octagon } from "./🧰️bench-b.ts";
import { panel } from "./figure-panels.ts";
import type { Scale, Sheet, V } from "./🧰️bench-b.ts";

const a = new Atelier("👤️humans/basketball-player", { "hull-deep": "nylon-clothing", hull: "nylon-clothing", "hull-lift": "nylon-clothing", holo: "ball-composite", visor: "skin", cyan: "nylon-clothing", magenta: "nylon-clothing", glow: "nylon-clothing" });
a.datum = 1.047;
const skin = { material: "skin" }, shoe = { material: "leather-shoe" }, head = { material: "hair" }, ball = { material: "ball-composite", role: "body" } as const;
const SIDES = [["l", 1], ["r", -1]] as const;
const HELMET: V[] = [[-0.09, 1.745], [0.05, 1.745], [0.099, 1.795], [0.099, 1.89], [0.075, 1.94], [0.025, 1.989], [-0.09, 1.989], [-0.14, 1.94], [-0.14, 1.8]];
const CHEEK: V[] = [[-0.07, 1.8], [0.06, 1.8], [0.099, 1.83], [0.099, 1.9], [0.06, 1.935], [-0.1, 1.935], [-0.125, 1.9], [-0.125, 1.83]];
const VISOR: V[] = [[-0.005, 1.85], [0.104, 1.832], [0.104, 1.888], [0.081, 1.918], [0.01, 1.918]];
const CHEST: V[] = [[-0.128, 1.372], [0.15, 1.372], [0.168, 1.44], [0.168, 1.6], [0.12, 1.675], [-0.06, 1.69], [-0.11, 1.66], [-0.131, 1.6]];
const FLANK: V[] = [[-0.12, 1.39], [0.14, 1.39], [0.155, 1.45], [0.155, 1.58], [0.11, 1.635], [-0.1, 1.635], [-0.122, 1.59]];
const PELVIS: V[] = box(-0.15, 0.93, 0.124, 1.14, 0.04);
const NECK: V[] = [[-0.085, 1.68], [0.03, 1.68], [0.02, 1.8], [-0.09, 1.8]];
const BOOT: V[] = [[-0.084, 0], [0.15, 0], [0.15, 0.05], [0.07, 0.11], [0.06, 0.2], [-0.06, 0.2], [-0.084, 0.1]];
const TOE: V[] = [[0.146, 0], [0.225, 0], [0.244, 0.019], [0.244, 0.035], [0.146, 0.052]];
const ORB: V[] = [[-0.1194, 0.0495], [-0.0495, 0.1194], [0.0495, 0.1194], [0.1194, 0.0495]];

/** 🧍️ 1:50 (plate level) and 1:100 (panel level). */
function detailed(s: Sheet, L: Scale): void {
  const fine = L === 50;
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    const z = (k: number, f: number, p: number) => [k, f, p] as const;
    const span = (p: number, q: number): [number, number] => (w > 0 ? [p, q] : [-q, -p]);
    s.lathe(`thigh-${side}`, `thigh-core-${side}`, "hull-deep", z(zl - 0.1, 1.9, 1.9), [[0.28, 0.07], [0.455, 0.058]], { far })
      .lathe(`thigh-${side}`, `shorts-${side}`, "hull-lift", z(zl, 2, 2), fine ? [[-0.03, 0.1], [0.02, 0.115], [0.3, 0.108], [0.33, 0.09]] : [[-0.03, 0.1], [0.02, 0.115], [0.33, 0.1]], { far })
      .lathe(`shank-${side}`, `knee-joint-${side}`, "hull-deep", z(zl - 0.2, 1.8, 1.4), [[-0.035, 0.055], [0.035, 0.055]], { far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z(zl + 0.1, 2.1, 1.5), fine ? [[0.03, 0.07], [0.12, 0.078], [0.36, 0.05], [0.385, 0.04]] : [[0.03, 0.074], [0.12, 0.078], [0.385, 0.046]], { far })
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", z(zl + 0.4, 2.4, 1), fine ? [[-0.084, 0.014], [0.15, 0.014], [0.15, 0.05], [0.07, 0.11], [0.06, 0.2], [-0.06, 0.2], [-0.084, 0.1]] : BOOT, w * 0.04, w * 0.165, shoe)
      .slab(`toe-${side}`, `toe-${side}`, "hull-deep", z(zl + 0.45, 2.5, 1.1), fine ? [[0.146, 0.014], [0.225, 0.014], [0.244, 0.022], [0.244, 0.035], [0.146, 0.052]] : TOE, w * 0.04, w * 0.155, shoe);
    if (fine)
      s.prism(`shank-${side}`, `knee-pad-${side}`, "hull-lift", z(zl + 0.2, 2.2, 1.6), [[-0.045, 0.04], [-0.03, 0.078], [0.04, 0.084], [0.062, 0.062], [0.03, 0.04]], -0.045, 0.045, { far })
        .prism(`shank-${side}`, `shin-light-${side}`, "cyan", z(zl + 0.3, 2.3, 1.7), [[0.11, 0.07], [0.11, 0.086], [0.3, 0.064], [0.3, 0.05]], -0.012, 0.012)
        .slab(`foot-${side}`, `sole-${side}`, "magenta", z(zl + 0.5, 2.6, 0.9), box(-0.086, 0, 0.148, 0.016), w * 0.036, w * 0.169, shoe)
        .slab(`toe-${side}`, `toe-sole-${side}`, "magenta", z(zl + 0.55, 2.65, 0.95), box(0.146, 0, 0.238, 0.016), w * 0.036, w * 0.159, shoe);
    s.lathe(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", z(za - 0.2, 3.8, 2.2), [[-0.032, 0.036], [0.036, 0.036]], { far });
    if (fine)
      s.lathe(`upper-arm-${side}`, `arm-${side}`, "hull", z(za, 4, 2.4), [[0.072, 0.056], [0.32, 0.05], [0.336, 0.034]], { far })
        .lathe(`upper-arm-${side}`, `pauldron-${side}`, "hull-lift", z(za + 0.3, 4.3, 5), [[-0.036, 0.036], [-0.006, 0.068], [0.056, 0.068], [0.086, 0.036]], { far })
        .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", z(za + 0.1, 4.1, 2.5), [[0.018, 0.046], [0.09, 0.054], [0.25, 0.042], [0.268, 0.03]], { far })
        .lathe(`forearm-${side}`, `wristband-${side}`, "cyan", z(za + 0.2, 4.2, 2.6), [[0.2, 0.0555], [0.232, 0.0535]])
        .prism(`hand-${side}`, `hand-${side}`, "hull-deep", z(za + 0.15, 4.15, 2.55), [[-0.012, -0.04], [-0.012, 0.04], [0.06, 0.045], [0.108, 0.04], [0.108, -0.036], [0.07, -0.043]], ...span(-0.02, 0.018), skin)
        .prism(`hand-${side}`, `thumb-${side}`, "hull", z(za + 0.16, 4.16, 2.56), [[0.02, 0.034], [0.02, 0.056], [0.105, 0.06], [0.115, 0.046], [0.06, 0.034]], ...span(-0.03, -0.006), { ...skin, far })
        .prism(`fingers-${side}`, `fingers-${side}`, "hull", z(za + 0.13, 4.13, 2.53), [[0, -0.013], [0, 0.013], [0.05, 0.012], [0.064, 0], [0.05, -0.012]], -0.042, 0.045, { ...skin, far });
    else
      s.lathe(`upper-arm-${side}`, `arm-${side}`, "hull", z(za, 4, 5), [[-0.036, 0.036], [-0.006, 0.068], [0.056, 0.068], [0.086, 0.054], [0.336, 0.046]], { far })
        .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", z(za + 0.1, 4.1, 2.5), [[0.018, 0.052], [0.268, 0.04]], { far })
        .lathe(`forearm-${side}`, `wristband-${side}`, "cyan", z(za + 0.2, 4.2, 2.6), [[0.2, 0.0555], [0.24, 0.0535]])
        .prism(`hand-${side}`, `hand-${side}`, "hull-deep", z(za + 0.15, 4.15, 2.55), [[-0.012, -0.04], [-0.012, 0.04], [0.06, 0.046], [0.15, 0.036], [0.178, 0.012], [0.178, -0.014], [0.15, -0.038], [0.07, -0.043]], ...span(-0.02, 0.018), skin);
  }
  s.slab("pelvis", "pelvis", "hull-deep", [3, 1, 3.5], PELVIS, -0.185, 0.185)
    .block("torso", "waist-core", "hull-deep", [-0.1, 1.13, -0.13], [0.12, 1.39, 0.13]);
  if (fine)
    s.slab("torso", "abdomen-0", "hull", [3.2, 3, 3.6], [[-0.12, 1.152], [0.136, 1.152], [0.142, 1.245], [-0.123, 1.245]], -0.165, 0.165)
      .slab("torso", "abdomen-1", "hull", [3.2, 3, 3.7], [[-0.124, 1.262], [0.146, 1.262], [0.154, 1.355], [-0.128, 1.355]], -0.176, 0.176);
  else s.slab("torso", "abdomen", "hull", [3.2, 3, 3.6], [[-0.12, 1.152], [0.136, 1.152], [0.154, 1.355], [-0.128, 1.355]], -0.172, 0.172);
  s.slab("chest", "chest", "hull-lift", [3.5, 3.5, 4], CHEST, -0.125, 0.125)
    .slab("chest", "chest-flank-l", "hull-lift", [3.4, 3.4, 3.9], FLANK, 0.125, 0.2)
    .slab("chest", "chest-flank-r", "hull-lift", [3.4, 3.4, 3.9], FLANK, -0.2, -0.125)
    .slab("chest", "spine-light", "cyan", [3.7, 3.3, 4.4], box(-0.141, 1.45, -0.126, 1.6), -0.03, 0.03)
    .slab("neck", "neck", "hull-deep", [3.3, 3.1, 4.6], NECK, -0.06, 0.06, skin)
    .slab("head", "helmet", "hull-lift", [4, 6, 6], HELMET, -0.055, 0.055, head)
    .slab("head", "helmet-cheek-l", "hull-lift", [3.95, 5.9, 5.9], CHEEK, 0.055, 0.094, head)
    .slab("head", "helmet-cheek-r", "hull-lift", [3.95, 5.9, 5.9], CHEEK, -0.094, -0.055, head)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], VISOR, -0.08, 0.08, skin)
    .slab("head", "headband", "cyan", [4.3, 6.3, 5.7], [[-0.145, 1.938], [0.082, 1.938], [0.066, 1.956], [-0.133, 1.956]], -0.099, 0.099, head);
  s.on("front").strip("chest", "chevron", "magenta", 3.7, [[-0.075, 1.585], [0, 1.53], [0.075, 1.585], [0.075, 1.615], [0, 1.56], [-0.075, 1.615]]);
  s.on("elevation").strip("chest", "chevron", "magenta", 3.7, box(0.13, 1.53, 0.172, 1.615));
  s.on("plan").strip("chest", "chevron", "magenta", 4.4, box(0.146, -0.075, 0.172, 0.075));
  s.fore("chest", "chevron", "magenta", [[-0.075, 1.585], [0, 1.53], [0.075, 1.585], [0.075, 1.615], [0, 1.56], [-0.075, 1.615]], 0.16, 0.176);
  if (fine) {
    s.on("front").seam("chest", "chest-seam-l", "cyan", 3.6, [[0.125, 1.64], [0.125, 1.39]]).seam("chest", "chest-seam-r", "cyan", 3.6, [[-0.125, 1.64], [-0.125, 1.39]]).seam("head", "helmet-seam", "cyan", 6.1, [[0, 1.956], [0, 1.989]]);
    s.on("elevation").seam("head", "helmet-seam", "cyan", 4.1, [[-0.14, 1.9], [-0.07, 1.935]]).strip("head", "comm", "magenta", 4.35, octagon(-0.045, 1.865, 0.02));
    s.on("plan").seam("head", "helmet-seam", "cyan", 6.1, [[-0.14, 0], [0.06, 0]]);
    for (const [side, w] of SIDES) s.side("head", `comm-${side}`, "magenta", octagon(-0.045, 1.865, 0.02), w * 0.09, w * 0.101, head);
  }
  s.lathe("ball", "ball", "holo", [7, 7, 8], ORB, ball).lathe("ball", "ball-belt", "cyan", [7.1, 7.1, 8.1], fine ? [[-0.012, 0.1225], [0.012, 0.1225]] : [[-0.02, 0.1225], [0.02, 0.1225]], { material: "ball-composite" });
  if (fine) s.lathe("ball", "ball-pole-a", "magenta", [7.2, 7.2, 8.2], [[0.1194, 0.03], [0.1244, 0.03]], { material: "ball-composite" }).lathe("ball", "ball-pole-b", "magenta", [7.2, 7.2, 8.2], [[-0.1244, 0.03], [-0.1194, 0.03]], { material: "ball-composite" });
}

/** 🧍️ 1:200 (module level): one module per rigid group in two navy steps, the helmet the raised part; visor, chest node and ball belt are the lights. */
function small(s: Sheet): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", [zl, 2, 2], [[-0.03, 0.105], [0.33, 0.1], [0.36, 0.066], [0.46, 0.06]], { far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", [zl + 0.1, 2.1, 1.5], [[0, 0.076], [0.39, 0.05]], { far })
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", [zl + 0.4, 2.4, 1], [[-0.084, 0], [0.2, 0], [0.244, 0.04], [0.07, 0.12], [0.06, 0.2], [-0.06, 0.2], [-0.084, 0.1]], w * 0.04, w * 0.165, shoe)
      .lathe(`upper-arm-${side}`, `arm-${side}`, "hull", [za, 4, 5], [[-0.03, 0.066], [0.08, 0.066], [0.34, 0.046]], { far })
      .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull", [za + 0.1, 4.1, 2.5], [[0, 0.052], [0.28, 0.04]], { far })
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", [za + 0.15, 4.15, 2.55], [[-0.012, -0.04], [-0.012, 0.04], [0.14, 0.04], [0.178, 0.002], [0.14, -0.04]], -0.03, 0.03, skin);
  }
  s.slab("pelvis", "pelvis", "hull-deep", [3, 1, 3.5], box(-0.15, 0.93, 0.124, 1.15, 0.04), -0.185, 0.185)
    .slab("chest", "trunk", "hull", [3.5, 3.5, 4], [[-0.125, 1.15], [0.14, 1.15], [0.168, 1.44], [0.168, 1.62], [0.108, 1.68], [0.03, 1.68], [0.02, 1.79], [-0.09, 1.79], [-0.085, 1.69], [-0.131, 1.644], [-0.131, 1.4]], -0.2, 0.2, { weights: [{ bone: "chest", weight: 0.6 }, { bone: "pelvis", weight: 0.4 }] })
    .slab("chest", "chest-node", "magenta", [3.7, 3.7, 4.4], box(0.14, 1.52, 0.178, 1.6), -0.06, 0.06)
    .slab("head", "helmet", "hull-lift", [4, 6, 6], [[-0.1, 1.745], [0.059, 1.745], [0.099, 1.785], [0.099, 1.949], [0.059, 1.989], [-0.1, 1.989], [-0.14, 1.949], [-0.14, 1.785]], -0.094, 0.094, head)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(-0.005, 1.84, 0.104, 1.92), -0.097, 0.097, skin)
    .lathe("ball", "ball", "holo", [7, 7, 8], ORB, ball)
    .lathe("ball", "ball-belt", "cyan", [7.1, 7.1, 8.1], [[-0.025, 0.1225], [0.025, 0.1225]], { material: "ball-composite" });
}

/** 🧍️ 1:500 (glyph level): helmet with a cyan visor band over a trunk wedge, two plates per limb, the ball as a teal octagon. */
function tiny(s: Sheet): void {
  for (const [side, w] of SIDES) {
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", [side === "l" ? 2 : 5, 2, 2], [[-0.03, 0.105], [0.46, 0.066]])
      .lathe(`shank-${side}`, `shank-${side}`, "hull-deep", [side === "l" ? 2.1 : 5.1, 2.1, 1.5], [[0, 0.076], [0.39, 0.052]])
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", [side === "l" ? 2.4 : 5.4, 2.4, 1], [[-0.084, 0], [0.2, 0], [0.244, 0.044], [0.06, 0.18], [-0.084, 0.18]], w * 0.04, w * 0.165, shoe)
      .lathe(`upper-arm-${side}`, `arm-${side}`, "hull-deep", [side === "l" ? 1 : 6, 4, 5], [[-0.03, 0.066], [0.34, 0.05]])
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", [side === "l" ? 1.1 : 6.1, 4.1, 2.5], [[0, 0.052], [0.44, 0.038]]);
  }
  s.slab("pelvis", "pelvis", "hull-deep", [3, 1, 3.5], box(-0.15, 0.93, 0.124, 1.16, 0.04), -0.185, 0.185)
    .slab("chest", "trunk", "hull", [3.5, 3.5, 4], [[-0.125, 1.15], [0.14, 1.15], [0.168, 1.44], [0.168, 1.6], [0.068, 1.7], [-0.031, 1.7], [-0.131, 1.6], [-0.131, 1.4]], -0.2, 0.2, { weights: [{ bone: "chest", weight: 0.6 }, { bone: "pelvis", weight: 0.4 }] })
    .slab("head", "helmet", "hull", [4, 6, 6], [[-0.06, 1.745], [0.019, 1.745], [0.099, 1.825], [0.099, 1.909], [0.019, 1.989], [-0.06, 1.989], [-0.14, 1.909], [-0.14, 1.825]], -0.094, 0.094, head)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(-0.02, 1.83, 0.103, 1.91), -0.097, 0.097, skin)
    .lathe("ball", "ball", "holo", [7, 7, 8], ORB, ball);
}

const T = (en: string, de: string) => ({ en, de });
const fifty = a.sheet(50);
detailed(fifty, 50);
fifty.decide(
  {
    essence: T("A tall plated athlete: raised shorts shells over dark thigh cores, knee pads, greaves with a cyan shin light, high-top boots on magenta soles, two abdomen rings over a dark core, a stepped chest shell with a magenta chevron and a cyan spine light, pauldrons, gauntlets with a cyan wristband, a helmet whose face is a cyan visor under a cyan headband, and the ball as a faceted hologram orb with a cyan belt and magenta poles, the part that leaves the figure.", "Ein großer Athlet in Platten: erhabene Shortsschalen über dunklen Oberschenkelkernen, Knieschoner, Beinschienen mit cyanfarbenem Schienbeinlicht, hohe Stiefel auf magentafarbenen Sohlen, zwei Bauchringe über einem dunklen Kern, eine gestufte Brustschale mit magentafarbenem Winkel und cyanfarbenem Rückenlicht, Schulterstücke, Stulpen mit cyanfarbenem Schweißband, ein Helm, dessen Gesicht ein cyanfarbenes Visier unter einem cyanfarbenen Stirnband ist, und der Ball als facettierte Hologrammkugel mit cyanfarbenem Gürtel und magentafarbenen Polen, der Teil, der die Figur verlässt."),
    proportions: T("Stature 1.99 m at rest, 0.52 m over the pauldrons, the measured joints of hip, knee, ankle, shoulder, elbow and wrist; the ball keeps its 0.239 m across the flats; every edge straight, round sections octagons.", "Körperhöhe 1,99 m in Ruhe, 0,52 m über die Schulterstücke, die gemessenen Gelenke von Hüfte, Knie, Knöchel, Schulter, Ellbogen und Handgelenk; der Ball behält 0,239 m Schlüsselweite; jede Kante gerade, runde Querschnitte Achtecke."),
    simplified: T("Every part is a turned or prismatic solid on its bone, so the low dribbling stance reads in all three views: limbs turned about their bones, trunk and head as plates pushed across in steps (chest centre and flanks, helmet and cheeks); the hand is palm, thumb and one finger block.", "Jedes Teil ist ein Dreh- oder Prismenkörper auf seinem Knochen, damit die tiefe Dribbelhaltung in allen drei Ansichten stimmt: Glieder um ihre Knochen gedreht, Rumpf und Kopf als gestuft quer geschobene Platten (Brustmitte und Flanken, Helm und Wangen); die Hand ist Handfläche, Daumen und ein Fingerblock."),
    omitted: T("Face, hair and ears, jersey mesh and number, laces, single fingers, the seams of the ball.", "Gesicht, Haar und Ohren, Trikotnetz und Nummer, Schnürsenkel, einzelne Finger, die Nähte des Balls."),
  },
  {
    essence: T("The same athlete as a body: octagonal limb shells with open knee and elbow joints, shorts shells, knee pads, proud shin lights and wristbands, boots on magenta soles, abdomen rings round a dark core, a stepped chest with chevron and spine light, a stepped helmet with visor, headband and comm nodes, the octagonal orb with belt and poles.", "Derselbe Athlet als Körper: achteckige Gliederschalen mit offenen Knie- und Ellbogengelenken, Shortsschalen, Knieschoner, vorstehende Schienbeinlichter und Schweißbänder, Stiefel auf magentafarbenen Sohlen, Bauchringe um einen dunklen Kern, eine gestufte Brust mit Winkel und Rückenlicht, ein gestufter Helm mit Visier, Stirnband und Funkknoten, die achteckige Kugel mit Gürtel und Polen."),
    proportions: T("Extents of the measured body at rest; octagons of the drawn flat-to-flat width.", "Ausmaße des gemessenen Körpers in Ruhe; Achtecke der gezeichneten Schlüsselweite."),
    simplified: T("One rigid shell per bone; slopes across the body are steps of plates.", "Eine starre Schale je Knochen; Schrägen quer zum Körper sind Plattenstufen."),
    omitted: T("Seam lines without volume, face, single fingers.", "Fugenlinien ohne Volumen, Gesicht, einzelne Finger."),
  },
);
const hundred = a.sheet(100);
detailed(hundred, 100);
hundred.decide(
  {
    essence: T("The plated athlete in panels: shorts shells over thigh cores, greaves, boots, one abdomen ring, the stepped chest with chevron and spine light, arms with pauldron, gauntlets with wristband, wedge hands, the visor helmet with headband, the hologram orb with its cyan belt.", "Der Platten-Athlet in Paneelen: Shortsschalen über Oberschenkelkernen, Beinschienen, Stiefel, ein Bauchring, die gestufte Brust mit Winkel und Rückenlicht, Arme mit Schulterstück, Stulpen mit Schweißband, Keilhände, der Visierhelm mit Stirnband, die Hologrammkugel mit cyanfarbenem Gürtel."),
    proportions: T("Joints and extents of 1:50; wristband and ball belt widened to 40 mm.", "Gelenke und Ausmaße von 1:50; Schweißband und Ballgürtel auf 40 mm verbreitert."),
    simplified: T("Abdomen rings, pauldron and upper arm, palm and fingers are merged; the shells have fewer steps.", "Bauchringe, Schulterstück und Oberarm, Handfläche und Finger sind zusammengefasst; die Schalen haben weniger Stufen."),
    omitted: T("Knee pads, shin lights, soles, comm nodes, seams, ball poles, thumb.", "Knieschoner, Schienbeinlichter, Sohlen, Funkknoten, Fugen, Ballpole, Daumen."),
  },
  {
    essence: T("The 1:100 body: one shell per limb segment, shorts shells, one abdomen ring, the stepped chest and helmet, wedge hands, orb with belt.", "Der 1:100-Körper: eine Schale je Gliedsegment, Shortsschalen, ein Bauchring, gestufte Brust und Helm, Keilhände, Kugel mit Gürtel."),
    proportions: T("Extents of the 1:50 body.", "Ausmaße des 1:50-Körpers."),
    simplified: T("Shells with one taper each; boots stand without a separate sole.", "Schalen mit je einer Verjüngung; Stiefel ohne eigene Sohle."),
    omitted: T("Knee pads, small lights, comm nodes, poles.", "Knieschoner, kleine Lichter, Funkknoten, Pole."),
  },
);
const twoHundred = a.sheet(200);
small(twoHundred);
twoHundred.decide(
  {
    essence: T("A plated athlete in modules: thigh with shorts step, shin, high boot, pelvis, one trunk wedge with a magenta chest node, arm, gauntlet and block hand, the raised helmet with a cyan visor band, and the teal orb with its cyan belt.", "Ein Platten-Athlet in Modulen: Oberschenkel mit Shortsstufe, Schienbein, hoher Stiefel, Becken, ein Rumpfkeil mit magentafarbenem Brustknoten, Arm, Stulpe und Blockhand, der erhabene Helm mit cyanfarbenem Visierband und die petrolfarbene Kugel mit cyanfarbenem Gürtel."),
    proportions: T("Measured joints and extents; visor band 80 mm, chest node 80 by 120 mm, belt 50 mm so they print.", "Gemessene Gelenke und Ausmaße; Visierband 80 mm, Brustknoten 80 mal 120 mm, Gürtel 50 mm, damit sie drucken."),
    simplified: T("Abdomen and chest are one wedge on the chest bone, boot and toe one wedge, two navy steps only.", "Bauch und Brust sind ein Keil auf dem Brustknochen, Stiefel und Zehe ein Keil, nur zwei Marinestufen."),
    omitted: T("Open joints, pauldrons, wristbands, headband, spine light, fingers.", "Offene Gelenke, Schulterstücke, Schweißbänder, Stirnband, Rückenlicht, Finger."),
  },
  {
    essence: T("The 1:200 body: tapered octagonal limbs, boot wedges, pelvis block, trunk wedge with proud chest node, helmet block with visor band, orb with belt.", "Der 1:200-Körper: verjüngte achteckige Glieder, Stiefelkeile, Beckenblock, Rumpfkeil mit vorstehendem Brustknoten, Helmblock mit Visierband, Kugel mit Gürtel."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per module; the trunk wedge is shared by chest and pelvis.", "Ein Körper je Modul; der Rumpfkeil wird von Brust und Becken getragen."),
    omitted: T("Joints, fingers, small lights.", "Gelenke, Finger, kleine Lichter."),
  },
);
const fiveHundred = a.sheet(500);
tiny(fiveHundred);
fiveHundred.decide(
  {
    essence: T("A 4 mm navy glyph: helmet octagon with a cyan visor band over a trunk wedge, two plates per leg and arm, boot wedges, and the ball as a teal octagon beside the figure.", "Eine 4 mm große marineblaue Glyphe: Helmachteck mit cyanfarbenem Visierband über einem Rumpfkeil, zwei Platten je Bein und Arm, Stiefelkeile und der Ball als petrolfarbenes Achteck neben der Figur."),
    proportions: T("Measured stature and extents; chamfers of 80 to 100 mm.", "Gemessene Körperhöhe und Ausmaße; Fasen von 80 bis 100 mm."),
    simplified: T("Forearm and hand are one plate, far limbs take the colour of the near ones.", "Unterarm und Hand sind eine Platte, ferne Glieder tragen die Farbe der nahen."),
    omitted: T("Magenta, shorts step, joints, hands, every light but the visor band.", "Magenta, Shortsstufe, Gelenke, Hände, jedes Licht außer dem Visierband."),
  },
  {
    essence: T("The 1:500 body: helmet block with visor band, trunk wedge, pelvis block, tapered octagonal limbs, boot wedges, the octagonal orb.", "Der 1:500-Körper: Helmblock mit Visierband, Rumpfkeil, Beckenblock, verjüngte achteckige Glieder, Stiefelkeile, die achteckige Kugel."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per plate of the drawing.", "Ein Körper je Platte der Zeichnung."),
    omitted: T("Everything below 0.1 m.", "Alles unter 0,1 m."),
  },
);
const helmetSections = {
  50: [-0.03,0.79,[-0.073,0.068],[-0.028,0.117],[0.075,0.12],[0.119,0.101],[0.171,0.057]],
  100: [-0.03,0.79,[-0.073,0.064],[-0.02,0.119],[0.081,0.119],[0.129,0.09],[0.171,0.055]],
  200: [-0.03,0.8,[-0.073,0.059],[-0.011,0.119],[0.103,0.118],[0.171,0.054]],
  500: [-0.03,0.8,[-0.073,0.051],[0.006,0.119],[0.093,0.117],[0.171,0.051]],
} as const;
const chestSections = {
  50: [-0.053,1.34,[0.003,0.111],[0.068,0.146],[0.211,0.149],[0.284,0.112],[0.322,0.076]],
  100: [-0.053,1.34,[0.003,0.11],[0.078,0.149],[0.217,0.147],[0.285,0.11],[0.321,0.075]],
  200: [-0.053,1.34,[-0.218,0.107],[-0.116,0.136],[0.196,0.148],[0.282,0.109],[0.33,0.061]],
  500: [-0.053,1.36,[-0.218,0.098],[-0.092,0.139],[0.193,0.147],[0.33,0.061]],
} as const;
for(const sheet of a.sheets){
  panel(sheet, "helmet", helmetSections[sheet.scale]);
  panel(sheet, sheet.scale <= 100 ? "chest" : "trunk", chestSections[sheet.scale]);
}
a.write(T("Drawn and modelled by hand for the futuristic style on the rig of the asset at four scales; every part is a turned or prismatic solid on its bone, the same in the three drawings and in the body, so the dribbling stance, the jump shot and every clip read in all views.", "Von Hand für den futuristischen Stil auf dem Rig des Assets in vier Maßstäben gezeichnet und modelliert; jedes Teil ist ein Dreh- oder Prismenkörper auf seinem Knochen, in den drei Zeichnungen und im Körper derselbe, sodass Dribbelhaltung, Sprungwurf und jeder Clip in allen Ansichten stimmen."));
