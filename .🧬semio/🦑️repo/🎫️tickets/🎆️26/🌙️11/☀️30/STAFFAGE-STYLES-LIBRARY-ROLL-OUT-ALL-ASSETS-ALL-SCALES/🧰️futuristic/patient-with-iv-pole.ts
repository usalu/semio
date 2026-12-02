/** 🩺️ The patient with the IV pole, handcrafted futuristic at 1:50, 1:100, 1:200 and 1:500: a slight figure in a plated gown (two short skirt shells, waist ring, chest shell with a cyan pulse line), bare strut legs in slippers, a magenta wristband, a smooth visor helmet, and the pole as a light mast: octagonal plinth with an edge light, sleeve, segmented shaft on a dark core, pump module with a cyan screen, beam, and the infusion bag as a hologram blade hovering under the beam over a glowing drip emitter.
 * Trunk, skirts, helmet and mast are faceted shells about their bones; heights are floor heights (the rig stands on the floor), the mast is written along its own bone (it hangs below the floor at rest and stands on it in every pose).
 */
import { Atelier, box, octagon } from "./🧰️bench-b.ts";
import type { Scale, Sheet, V } from "./🧰️bench-b.ts";
import { shell, wall } from "./🧰️bench-d.ts";

const a = new Atelier("👤️humans/patient-with-iv-pole", { "hull-deep": "leg-skin", hull: "gown-cotton", "hull-lift": "gown-cotton", holo: "saline", visor: "skin", cyan: "gown-cotton", magenta: "cotton-shirt", glow: "saline" });
const skin = { material: "skin" }, felt = { material: "felt-slipper" }, hair = { material: "hair" }, steel = { material: "chromed-steel" }, castor = { material: "castor-polymer" }, pump = { material: "pump-housing" }, sock = { material: "ankle-skin" };
const SIDES = [["l", 1], ["r", -1]] as const;
const PULSE: V[] = [[0.178, -0.1], [0.178, -0.045], [0.24, -0.02], [0.135, 0.025], [0.178, 0.05], [0.178, 0.1], [0.162, 0.1], [0.162, 0.058], [0.112, 0.03], [0.215, -0.016], [0.162, -0.04], [0.162, -0.1]];
const BLADE: V[] = [[0.795, 0.09], [0.795, 0.13], [0.835, 0.17], [0.965, 0.17], [0.965, 0.05], [0.835, 0.05]];
const BEAM: V[] = [[0.985, -0.12], [1.002, -0.14], [1.022, -0.14], [1.022, 0.14], [1.002, 0.14], [0.985, 0.12]];
const P = [7, 4.5, 6.4] as const;

/** 🧍️ 1:50 (plate level) and 1:100 (panel level). */
function detailed(s: Sheet, fine: boolean): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull-deep", [zl - 0.1, 1.9, 1.9], [[0.28, 0.072], [0.455, 0.058]], { far });
    shell(s, `thigh-${side}`, `gown-skirt-${side}`, "hull-lift", [zl, 2.5, 2.2], fine ? [[0, 0.122], [0.04, 0.138], [0.3, 0.15], [0.345, 0.126]] : [[0, 0.126], [0.3, 0.15], [0.345, 0.126]], { ls: 0.7, at: [0, w * 0.012], far });
    s.lathe(`shank-${side}`, `knee-joint-${side}`, "hull-deep", [zl - 0.2, 1.8, 1.4], [[-0.03, 0.048], [0.03, 0.048]], { far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", [zl + 0.1, 2.1, 1.5], fine ? [[0.03, 0.058], [0.1, 0.068], [0.33, 0.046], [0.36, 0.04]] : [[0.03, 0.062], [0.1, 0.068], [0.36, 0.044]], { far, material: "leg-skin" })
      .lathe(`shank-${side}`, `sock-${side}`, "hull-lift", [zl + 0.2, 2.2, 1.6], [[0.365, 0.051], [0.425, 0.047]], { far, ...sock })
      .slab(`foot-${side}`, `slipper-${side}`, "hull-deep", [zl + 0.4, 2.4, 1], fine ? [[-0.045, 0.014], [0.168, 0.014], [0.168, 0.052], [0.07, 0.09], [-0.03, 0.09], [-0.045, 0.06]] : [[-0.045, 0], [0.168, 0], [0.168, 0.052], [0.07, 0.09], [-0.03, 0.09], [-0.045, 0.06]], w * 0.037, w * 0.141, felt)
      .slab(`toe-${side}`, `slipper-toe-${side}`, "hull-deep", [zl + 0.45, 2.5, 1.1], fine ? [[0.166, 0.014], [0.215, 0.014], [0.235, 0.028], [0.235, 0.04], [0.166, 0.056]] : [[0.166, 0], [0.215, 0], [0.235, 0.02], [0.235, 0.04], [0.166, 0.056]], w * 0.037, w * 0.141, felt);
    if (fine)
      s.slab(`foot-${side}`, `sole-${side}`, "magenta", [zl + 0.5, 2.6, 0.9], box(-0.047, 0, 0.167, 0.016), w * 0.034, w * 0.144, felt)
        .slab(`toe-${side}`, `toe-sole-${side}`, "magenta", [zl + 0.55, 2.65, 0.95], box(0.167, 0, 0.227, 0.016), w * 0.034, w * 0.144, felt);
    s.lathe(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", [za - 0.2, 3.8, 2.3], [[-0.03, 0.034], [0.03, 0.034]], { far, material: "skin" })
      .lathe(`arm-${side}`, `sleeve-${side}`, "hull", [za, 4, 5], fine ? [[-0.035, 0.04], [0, 0.068], [0.12, 0.066], [0.3, 0.052], [0.318, 0.036]] : [[-0.035, 0.04], [0, 0.068], [0.318, 0.05]], { far })
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull-lift", [za + 0.1, 4.1, 2.5], fine ? [[0.02, 0.044], [0.07, 0.054], [0.2, 0.046], [0.218, 0.034]] : [[0.02, 0.05], [0.218, 0.042]], { far })
      .lathe(`forearm-${side}`, `wrist-${side}`, "hull-deep", [za + 0.05, 4.05, 2.45], [[0.21, 0.03], [0.262, 0.028]], { far, ...skin })
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", [za + 0.15, 4.15, 2.55], [[-0.004, -0.038], [-0.004, 0.04], [0.06, 0.044], [0.1, 0.026], [0.1, -0.026], [0.066, -0.042]], -0.019, 0.019, skin);
    if (fine) s.prism(`hand-${side}`, `thumb-${side}`, "hull", [za + 0.16, 4.16, 2.56], [[0.012, 0.03], [0.012, 0.05], [0.07, 0.054], [0.084, 0.042], [0.05, 0.03]], w > 0 ? -0.029 : 0.011, w > 0 ? -0.011 : 0.029, { ...skin, far });
  }
  s.lathe("forearm-l", "wristband", "magenta", [1.3, 4.3, 2.7], fine ? [[0.222, 0.0335], [0.246, 0.0335]] : [[0.218, 0.0345], [0.25, 0.0345]], { material: "cotton-shirt" });
  shell(s, "pelvis", "pelvis", "hull-deep", [3, 1, 3.5], [[-0.1, 0.082], [-0.055, 0.116], [0.09, 0.116]], { ls: 1.42 });
  if (fine) {
    shell(s, "lumbar", "waist", "hull", [3.2, 3, 3.6], [[0.005, 0.122], [0.03, 0.134], [0.145, 0.13], [0.168, 0.116]], { ls: 1.43 });
    shell(s, "torso", "chest", "hull-lift", [3.5, 3.5, 4], [[0.005, 0.12], [0.045, 0.144], [0.19, 0.146], [0.258, 0.11], [0.296, 0.068]], { ls: 1.46 });
    s.slab("lumbar", "tie-light", "cyan", [3.3, 3.1, 3.7], box(-0.146, 1.085, -0.132, 1.2), -0.02, 0.02);
  } else shell(s, "torso", "chest", "hull-lift", [3.5, 3.5, 4], [[-0.17, 0.122], [-0.14, 0.134], [-0.02, 0.13], [0.045, 0.144], [0.19, 0.146], [0.258, 0.11], [0.296, 0.068]], { ls: 1.46 });
  wall(s, "torso", "pulse-line", "cyan", [3.7, 3.7, 4.2], PULSE, fine ? -0.164 : -0.158, -0.14);
  s.slab("torso", "spine-light", "cyan", [3.7, 3.3, 4.4], box(-0.16, 1.28, -0.144, 1.46), -0.02, 0.02);
  shell(s, "neck", "neck", "hull-deep", [3.3, 3.1, 4.6], [[0.03, 0.054], [0.12, 0.05]], skin);
  shell(s, "neck", "collar", "hull", [3.8, 3.8, 4.7], fine ? [[-0.05, 0.075], [-0.02, 0.098], [0.03, 0.098], [0.055, 0.074]] : [[-0.05, 0.078], [-0.02, 0.098], [0.055, 0.078]], { ls: 1.1 });
  shell(s, "head", "helmet", "hull-lift", [4, 6, 6], fine ? [[-0.075, 0.045], [-0.035, 0.088], [0.03, 0.1], [0.1, 0.1], [0.135, 0.07], [0.153, 0.036]] : [[-0.075, 0.048], [-0.035, 0.092], [0.1, 0.1], [0.153, 0.04]], { ls: 0.8, ...hair });
  s.slab("head", "visor", "cyan", [4.2, 6.2, 5.8], [[0.03, 1.672], [0.117, 1.664], [0.117, 1.722], [0.098, 1.742], [0.04, 1.742]], -0.085, 0.085, skin);
  if (fine) s.slab("head", "ear-node-l", "magenta", [3.9, 6.1, 5.9], octagon(0.005, 1.7, 0.016), 0.079, 0.086, hair).slab("head", "ear-node-r", "magenta", [4.3, 6.1, 5.9], octagon(0.005, 1.7, 0.016), -0.086, -0.079, hair);
  s.prism("iv-grip", "mast-handle", "hull-lift", [6.8, 4.4, 6.3], octagon(0, 0, 0.012), -0.2, 0.03, steel)
    .prism("iv-grip", "mast-clamp", "hull-deep", [6.9, 4.45, 6.35], box(-0.05, -0.026, 0.05, 0.026, 0.012), -0.226, -0.174, steel);
  s.lathe("iv-pole", "mast-plinth", "hull-deep", [P[0], P[1], 0.5], fine ? [[-1, 0.21], [-0.978, 0.25], [-0.955, 0.25], [-0.935, 0.2]] : [[-1, 0.21], [-0.975, 0.25], [-0.935, 0.2]], castor)
    .lathe("iv-pole", "mast-edge-light", "cyan", [P[0] + 0.05, P[1] + 0.05, 0.55], fine ? [[-0.975, 0.2535], [-0.96, 0.2535]] : [[-0.98, 0.2535], [-0.952, 0.2535]], castor)
    .lathe("iv-pole", "mast-sleeve", "hull-lift", [P[0] + 0.1, P[1] + 0.1, 0.7], [[-0.935, 0.05], [-0.9, 0.05], [-0.85, 0.03]], castor)
    .lathe("iv-pole", "mast-core", "hull-deep", [P[0] - 0.1, P[1] - 0.1, 0.6], [[-0.85, 0.011], [0.99, 0.011]], steel);
  if (fine)
    s.lathe("iv-pole", "mast-shaft-0", "hull", [P[0], P[1], 0.62], [[-0.83, 0.02], [-0.3, 0.02]], steel)
      .lathe("iv-pole", "mast-shaft-1", "hull", [P[0], P[1], 0.63], [[-0.28, 0.02], [0.13, 0.02]], steel)
      .lathe("iv-pole", "mast-shaft-2", "hull", [P[0], P[1], 0.64], [[0.35, 0.02], [0.78, 0.02]], steel);
  else s.lathe("iv-pole", "mast-shaft-0", "hull", [P[0], P[1], 0.62], [[-0.83, 0.025], [0.12, 0.025]], steel).lathe("iv-pole", "mast-shaft-2", "hull", [P[0], P[1], 0.64], [[0.36, 0.025], [0.78, 0.025]], steel);
  s.prism("iv-pole", "pump", "hull-lift", [P[0] + 0.2, P[1] + 0.2, 6.5], box(0.15, -0.115, 0.33, -0.012, 0.02), -0.07, 0.07, pump)
    .prism("iv-pole", "pump-screen", "cyan", [P[0] + 0.25, P[1] + 0.25, 6.45], fine ? box(0.235, -0.122, 0.3, -0.112) : box(0.225, -0.13, 0.305, -0.11), -0.045, 0.045, pump);
  wall(s, "iv-pole", "mast-beam", "hull", [P[0] + 0.3, P[1] + 0.3, 6.6], BEAM, -0.012, 0.012, steel);
  wall(s, "iv-pole", "bag-blade", "holo", [P[0] + 0.35, P[1] + 0.35, 6.55], BLADE, -0.018, 0.018, { material: "saline", role: "body" });
  wall(s, "iv-pole", "drip-emitter", "glow", [P[0] + 0.4, P[1] + 0.4, 6.5], fine ? box(0.772, 0.096, 0.787, 0.124) : box(0.755, 0.092, 0.785, 0.128), -0.012, 0.012);
}

/** 🧍️ 1:200 (module level). */
function small(s: Sheet): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    shell(s, `thigh-${side}`, `gown-skirt-${side}`, "hull", [zl, 2.5, 2.2], [[0, 0.126], [0.3, 0.15], [0.345, 0.1], [0.45, 0.064]], { ls: 0.7, at: [0, w * 0.012], far });
    s.lathe(`shank-${side}`, `shank-${side}`, "hull-deep", [zl + 0.1, 2.1, 1.5], [[0, 0.066], [0.42, 0.046]], { material: "leg-skin" })
      .slab(`foot-${side}`, `slipper-${side}`, "hull-deep", [zl + 0.4, 2.4, 1], [[-0.045, 0], [0.166, 0], [0.166, 0.056], [0.06, 0.1], [-0.045, 0.1]], w * 0.037, w * 0.141, felt)
      .slab(`toe-${side}`, `slipper-toe-${side}`, "hull-deep", [zl + 0.45, 2.5, 1.1], [[0.166, 0], [0.2, 0], [0.235, 0.035], [0.166, 0.056]], w * 0.037, w * 0.141, felt)
      .lathe(`arm-${side}`, `sleeve-${side}`, "hull", [za, 4, 5], [[-0.035, 0.066], [0.08, 0.066], [0.32, 0.048]], { far })
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", [za + 0.1, 4.1, 2.5], [[0, 0.05], [0.26, 0.038]], { far })
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", [za + 0.15, 4.15, 2.55], [[-0.004, -0.04], [-0.004, 0.04], [0.07, 0.04], [0.1, 0.01], [0.07, -0.04]], -0.03, 0.03, skin);
  }
  s.lathe("forearm-l", "wristband", "magenta", [1.3, 4.3, 2.7], [[0.19, 0.045], [0.25, 0.041]], { material: "cotton-shirt" });
  shell(s, "pelvis", "pelvis", "hull-deep", [3, 1, 3.5], [[-0.1, 0.082], [-0.055, 0.116], [0.1, 0.116]], { ls: 1.42 });
  shell(s, "torso", "trunk", "hull", [3.5, 3.5, 4], [[-0.17, 0.122], [0.045, 0.146], [0.19, 0.146], [0.296, 0.068]], { ls: 1.46 });
  shell(s, "neck", "collar", "hull-deep", [3.8, 3.8, 4.7], [[-0.03, 0.09], [0.06, 0.07]], { ls: 1.1, material: "gown-cotton" });
  shell(s, "head", "helmet", "hull-lift", [4, 6, 6], [[-0.075, 0.055], [-0.025, 0.1], [0.1, 0.1], [0.153, 0.048]], { ls: 0.8, ...hair });
  s.slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(0.03, 1.66, 0.119, 1.74), -0.086, 0.086, skin);
  s.prism("iv-grip", "mast-handle", "hull", [6.8, 4.4, 6.3], box(-0.025, -0.025, 0.025, 0.025), -0.2, 0.03, steel);
  s.lathe("iv-pole", "mast-plinth", "hull-deep", [P[0], P[1], 0.5], [[-1, 0.2], [-0.95, 0.25], [-0.88, 0.2]], castor)
    .lathe("iv-pole", "mast-shaft-0", "hull", [P[0], P[1], 0.62], [[-0.88, 0.035], [0.1, 0.03]], steel)
    .lathe("iv-pole", "mast-shaft-2", "hull", [P[0], P[1], 0.64], [[0.14, 0.03], [0.97, 0.028]], steel)
    .prism("iv-pole", "pump", "hull-lift", [P[0] + 0.2, P[1] + 0.2, 6.5], box(0.14, -0.13, 0.34, 0.0, 0.03), -0.07, 0.07, pump);
  wall(s, "iv-pole", "mast-beam", "hull", [P[0] + 0.3, P[1] + 0.3, 6.6], [[0.97, -0.1], [0.99, -0.14], [1.022, -0.14], [1.022, 0.14], [0.99, 0.14], [0.97, 0.1]], -0.03, 0.03, steel);
  wall(s, "iv-pole", "bag-blade", "holo", [P[0] + 0.35, P[1] + 0.35, 6.55], [[0.74, 0.08], [0.74, 0.14], [0.78, 0.18], [0.91, 0.18], [0.91, 0.04], [0.78, 0.04]], -0.03, 0.03, { material: "saline", role: "body" });
  wall(s, "iv-pole", "drip-emitter", "glow", [P[0] + 0.4, P[1] + 0.4, 6.5], box(0.68, 0.08, 0.74, 0.14), -0.03, 0.03);
}

/** 🧍️ 1:500 (glyph level). */
function tiny(s: Sheet): void {
  for (const [side, w] of SIDES) {
    const zl = side === "l" ? 2 : 5, za = side === "l" ? 1 : 6;
    shell(s, `thigh-${side}`, `gown-skirt-${side}`, "hull", [zl, 2.5, 2.2], [[0, 0.126], [0.3, 0.15], [0.44, 0.07]], { ls: 0.7, at: [0, w * 0.012] });
    s.lathe(`shank-${side}`, `shank-${side}`, "hull-deep", [zl + 0.1, 2.1, 1.5], [[0, 0.07], [0.42, 0.054]])
      .slab(`foot-${side}`, `slipper-${side}`, "hull-deep", [zl + 0.4, 2.4, 1], [[-0.045, 0], [0.19, 0], [0.235, 0.045], [0.08, 0.13], [-0.045, 0.13]], w * 0.037, w * 0.141, felt)
      .lathe(`arm-${side}`, `sleeve-${side}`, "hull-deep", [za, 4, 5], [[-0.035, 0.066], [0.33, 0.052]], { material: "gown-cotton" })
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", [za + 0.1, 4.1, 2.5], [[0, 0.054], [0.35, 0.042]]);
  }
  shell(s, "pelvis", "pelvis", "hull-deep", [3, 1, 3.5], [[-0.1, 0.082], [-0.055, 0.116], [0.1, 0.116]], { ls: 1.42 });
  shell(s, "torso", "trunk", "hull", [3.5, 3.5, 4], [[-0.17, 0.122], [0.045, 0.146], [0.19, 0.146], [0.3, 0.068]], { ls: 1.46 });
  shell(s, "head", "helmet", "hull", [4, 6, 6], [[-0.09, 0.05], [-0.04, 0.1], [0.103, 0.1], [0.153, 0.05]], { ls: 0.8, ...hair });
  s.slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(0.0, 1.655, 0.118, 1.74), -0.085, 0.085, skin);
  s.lathe("iv-pole", "mast-plinth", "hull-deep", [P[0], P[1], 0.5], [[-1, 0.17], [-0.92, 0.25], [-0.82, 0.15]], castor)
    .lathe("iv-pole", "mast-shaft-0", "hull", [P[0], P[1], 0.62], [[-0.82, 0.0625], [0.9, 0.05]], steel);
  wall(s, "iv-pole", "mast-beam", "hull", [P[0] + 0.3, P[1] + 0.3, 6.6], [[0.9, -0.06], [0.94, -0.14], [1.022, -0.14], [1.022, 0.14], [0.94, 0.14], [0.9, 0.06]], -0.06, 0.06, steel);
  wall(s, "iv-pole", "bag-blade", "holo", [P[0] + 0.35, P[1] + 0.35, 6.55], [[0.62, 0.1], [0.62, 0.16], [0.68, 0.22], [0.9, 0.22], [0.9, 0.05], [0.68, 0.05]], -0.05, 0.05, { material: "saline", role: "body" });
}

const T = (en: string, de: string) => ({ en, de });
const sheets: Record<Scale, () => void> = {
  50: () => {
    const s = a.sheet(50);
    detailed(s, true);
    s.decide(
      {
        essence: T("A slight patient in a plated gown: two short skirt shells over bare thigh cores, slim strut shins with sock rings, slippers on magenta soles, a waist ring with the cyan tie light at the back, a chest shell with a cyan pulse line and spine light, sleeves, bare wrists, a magenta wristband on the left, a collar ring, a smooth helmet with a cyan visor and magenta ear nodes; the pole is a light mast held by a handle: octagonal plinth with a cyan edge light, sleeve, three shaft segments on a dark core, a pump module with a cyan screen, a beam, and the infusion bag as a hologram blade hovering under the beam over a glowing drip emitter.", "Ein schmaler Patient im Plattenkittel: zwei kurze Schoßschalen über nackten Oberschenkelkernen, schlanke Strebenschienbeine mit Sockenringen, Hausschuhe auf magentafarbenen Sohlen, ein Taillenring mit cyanfarbenem Bindelicht hinten, eine Brustschale mit cyanfarbener Pulslinie und Rückenlicht, Ärmel, nackte Handgelenke, links ein magentafarbenes Armband, ein Kragenring, ein glatter Helm mit cyanfarbenem Visier und magentafarbenen Ohrknoten; der Ständer ist ein an einem Griff gehaltener Lichtmast: achteckiger Sockel mit cyanfarbenem Kantenlicht, Hülse, drei Schaftsegmente auf dunklem Kern, ein Pumpenmodul mit cyanfarbenem Schirm, ein Balken und der Infusionsbeutel als Hologrammklinge, die unter dem Balken über einem leuchtenden Tropfgeber schwebt."),
        proportions: T("Stature 1.81 m, 0.43 m across the chest, the measured joints; the mast is 2.02 m tall on a plinth 0.5 m across, the beam 0.28 m wide; every edge straight, round sections octagons.", "Körperhöhe 1,81 m, 0,43 m über die Brust, die gemessenen Gelenke; der Mast ist 2,02 m hoch auf einem 0,5 m breiten Sockel, der Balken 0,28 m breit; jede Kante gerade, runde Querschnitte Achtecke."),
        simplified: T("Trunk, skirts, helmet and mast are faceted shells about their bones, chamfered from the side and from ahead; the five castor legs are one octagonal plinth, the bag one blade, the hand a fist block with a thumb.", "Rumpf, Schöße, Helm und Mast sind facettierte Schalen um ihre Knochen, von der Seite und von vorn gefast; die fünf Rollenbeine sind ein achteckiger Sockel, der Beutel eine Klinge, die Hand ein Faustblock mit Daumen."),
        omitted: T("Face, hair, gown ties and lapels, single fingers, castors, the infusion line.", "Gesicht, Haar, Kittelbänder und Revers, einzelne Finger, Rollen, der Infusionsschlauch."),
      },
      {
        essence: T("The same patient as a body: octagonal skirt, waist, chest and helmet shells, octagonal limbs with open joints, proud lights, the mast as octagonal rings with a pump prism, a beam and a hovering blade.", "Derselbe Patient als Körper: achteckige Schoß-, Taillen-, Brust- und Helmschalen, achteckige Glieder mit offenen Gelenken, vorstehende Lichter, der Mast als Achteckringe mit Pumpenprisma, Balken und schwebender Klinge."),
        proportions: T("Extents of the measured body at rest; octagons of the drawn flat-to-flat widths.", "Ausmaße des gemessenen Körpers in Ruhe; Achtecke der gezeichneten Schlüsselweiten."),
        simplified: T("One rigid shell per bone, each a stack of tapered octagonal rings; the blade and the emitter hover.", "Eine starre Schale je Knochen, jede ein Stapel verjüngter Achteckringe; Klinge und Geber schweben."),
        omitted: T("Face, single fingers, castors, the line.", "Gesicht, einzelne Finger, Rollen, der Schlauch."),
      },
    );
  },
  100: () => {
    const s = a.sheet(100);
    detailed(s, false);
    s.decide(
      {
        essence: T("The plated patient in panels: skirt shells over thigh cores, strut shins with sock rings, slippers, one trunk shell with pulse line and spine light, sleeves, bare wrists with the magenta wristband, collar, visor helmet; the mast with plinth and edge light, sleeve, two shaft segments on the core, pump with screen, beam, hovering bag blade and glowing emitter.", "Der Platten-Patient in Paneelen: Schoßschalen über Oberschenkelkernen, Strebenschienbeine mit Sockenringen, Hausschuhe, eine Rumpfschale mit Pulslinie und Rückenlicht, Ärmel, nackte Handgelenke mit dem magentafarbenen Armband, Kragen, Visierhelm; der Mast mit Sockel und Kantenlicht, Hülse, zwei Schaftsegmenten auf dem Kern, Pumpe mit Schirm, Balken, schwebender Beutelklinge und leuchtendem Geber."),
        proportions: T("Joints and extents of 1:50; lights widened to 20 to 30 mm, the shaft to 50 mm.", "Gelenke und Ausmaße von 1:50; Lichter auf 20 bis 30 mm verbreitert, der Schaft auf 50 mm."),
        simplified: T("Waist and chest are one shell on the torso, the shells have fewer steps, the shaft two segments.", "Taille und Brust sind eine Schale am Rumpf, die Schalen haben weniger Stufen, der Schaft zwei Segmente."),
        omitted: T("Tie light, soles, ear nodes, thumb.", "Bindelicht, Sohlen, Ohrknoten, Daumen."),
      },
      {
        essence: T("The 1:100 body: one octagonal shell per part, the mast in rings with pump, beam, blade and emitter.", "Der 1:100-Körper: eine achteckige Schale je Teil, der Mast in Ringen mit Pumpe, Balken, Klinge und Geber."),
        proportions: T("Extents of the 1:50 body.", "Ausmaße des 1:50-Körpers."),
        simplified: T("Shells with fewer rings; slippers stand without a separate sole.", "Schalen mit weniger Ringen; Hausschuhe ohne eigene Sohle."),
        omitted: T("Small lights, thumb.", "Kleine Lichter, Daumen."),
      },
    );
  },
  200: () => {
    const s = a.sheet(200);
    small(s);
    s.decide(
      {
        essence: T("A plated patient in modules: gown skirts tapering to the knee, dark shins, slippers, pelvis, one trunk shell, collar, arms with a magenta wristband on the left, block hands, the raised helmet with a cyan visor band; the mast as plinth, two shaft segments, pump module, beam, the hovering teal blade and a glowing emitter block.", "Ein Platten-Patient in Modulen: zum Knie verjüngte Kittelschöße, dunkle Schienbeine, Hausschuhe, Becken, eine Rumpfschale, Kragen, Arme mit magentafarbenem Armband links, Blockhände, der erhabene Helm mit cyanfarbenem Visierband; der Mast als Sockel, zwei Schaftsegmente, Pumpenmodul, Balken, die schwebende petrolfarbene Klinge und ein leuchtender Geberblock."),
        proportions: T("Measured joints and extents; visor band 80 mm, wristband 60 mm, shaft 60 to 70 mm, hover gap 60 mm so they print.", "Gemessene Gelenke und Ausmaße; Visierband 80 mm, Armband 60 mm, Schaft 60 bis 70 mm, Schwebespalt 60 mm, damit sie drucken."),
        simplified: T("Skirt and thigh are one module, plinth and sleeve one, two navy steps and the raised helmet and pump.", "Schoß und Oberschenkel sind ein Modul, Sockel und Hülse eines, zwei Marinestufen und der erhabene Helm und die Pumpe."),
        omitted: T("Open joints, core, edge light, screen, pulse line, spine light, clamp.", "Offene Gelenke, Kern, Kantenlicht, Schirm, Pulslinie, Rückenlicht, Klemme."),
      },
      {
        essence: T("The 1:200 body: octagonal modules for skirts, shins, trunk, helmet, arms and mast, slipper wedges, pump prism, beam, hovering blade.", "Der 1:200-Körper: achteckige Module für Schöße, Schienbeine, Rumpf, Helm, Arme und Mast, Hausschuhkeile, Pumpenprisma, Balken, schwebende Klinge."),
        proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
        simplified: T("One solid or one stack of rings per module.", "Ein Körper oder ein Ringstapel je Modul."),
        omitted: T("Joints, small lights.", "Gelenke, kleine Lichter."),
      },
    );
  },
  500: () => {
    const s = a.sheet(500);
    tiny(s);
    s.decide(
      {
        essence: T("A 4 mm navy glyph: helmet with a cyan visor band over a faceted trunk, two gown plates, shins and slippers, arm plates, and beside it the mast: plinth, one tapered shaft, beam and the bag as a teal blade docked under it.", "Eine 4 mm große marineblaue Glyphe: Helm mit cyanfarbenem Visierband über einem facettierten Rumpf, zwei Kittelplatten, Schienbeine und Hausschuhe, Armplatten und daneben der Mast: Sockel, ein verjüngter Schaft, Balken und der Beutel als petrolfarbene Klinge darunter angedockt."),
        proportions: T("Measured stature and extents; the shaft widened to 125 mm, the beam to 120 mm, the blade to 170 by 280 mm.", "Gemessene Körperhöhe und Ausmaße; der Schaft auf 125 mm verbreitert, der Balken auf 120 mm, die Klinge auf 170 mal 280 mm."),
        simplified: T("Forearm and hand are one plate, slipper and toe one wedge, far limbs take the colour of the near ones.", "Unterarm und Hand sind eine Platte, Hausschuh und Zehe ein Keil, ferne Glieder tragen die Farbe der nahen."),
        omitted: T("Magenta, pump, handle, emitter, collar, every light but the visor band.", "Magenta, Pumpe, Griff, Geber, Kragen, jedes Licht außer dem Visierband."),
      },
      {
        essence: T("The 1:500 body: helmet and trunk shells, pelvis, gown shells, tapered limbs, slipper wedges, the mast as plinth, shaft, beam and blade.", "Der 1:500-Körper: Helm- und Rumpfschale, Becken, Kittelschalen, verjüngte Glieder, Hausschuhkeile, der Mast als Sockel, Schaft, Balken und Klinge."),
        proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
        simplified: T("One solid or ring stack per plate of the drawing.", "Ein Körper oder Ringstapel je Platte der Zeichnung."),
        omitted: T("Everything below 0.1 m.", "Alles unter 0,1 m."),
      },
    );
  },
};
for (const scale of [50, 100, 200, 500] as const) sheets[scale]();
a.write(T("Drawn and modelled by hand for the futuristic style on the rig of the asset at four scales; trunk, skirts, helmet and mast are faceted shells about their bones, limbs turned, pump, beam and blade prismatic solids, the same in the three drawings and in the body, so the slow walk and every pose read in all views.", "Von Hand für den futuristischen Stil auf dem Rig des Assets in vier Maßstäben gezeichnet und modelliert; Rumpf, Schöße, Helm und Mast sind facettierte Schalen um ihre Knochen, Glieder gedreht, Pumpe, Balken und Klinge prismatische Körper, in den drei Zeichnungen und im Körper dieselben, sodass der langsame Gang und jede Pose in allen Ansichten stimmen."));
