/** 🛴️ The child on a kick scooter, handcrafted futuristic at 1:50, 1:100, 1:200 and 1:500: a small plated rider with a big visor helmet, knee pads and a pack module with a spine light, on a scooter whose deck is a chamfered slab over a cyan under-glow, whose stem carries a light line and whose wheels are cyan light rings with a floating rotor and a magenta hub. `bun child-on-kick-scooter.ts` writes the rendition.
 * Every part of the rider is one solid on its bone (turned limbs, plates pushed across the trunk in steps), drawn and modelled from the same numbers, because the crouch on the deck bends every joint; the scooter is plates pushed across the frame.
 */
import { Atelier, box, octagon } from "./🧰️bench-b.ts";
import { panel } from "./figure-panels.ts";
import type { Scale, Sheet, V } from "./🧰️bench-b.ts";

const a = new Atelier("👤️humans/child-on-kick-scooter", { "hull-deep": "zip-jacket", hull: "zip-jacket", "hull-lift": "zip-jacket", holo: "nylon-backpack", visor: "skin-child", cyan: "zip-jacket", magenta: "zip-jacket", glow: "zip-jacket" });
const leg = { material: "leggings-knit" }, shoe = { material: "sneaker-textile" }, lid = { material: "helmet-eps" }, skin = { material: "skin-child" }, pack = { material: "nylon-backpack" }, deck = { material: "alu-deck" }, stem = { material: "alu-stem" }, grip = { material: "rubber-grip" }, tyre = { material: "pu-wheel" };
const SIDES = [["l", 1], ["r", -1]] as const;
const WHEELS = [["wheel-rear", -0.14], ["wheel-front", 0.42]] as const;
const HELMET: V[] = [[-0.08, 1.085], [0.07, 1.085], [0.121, 1.135], [0.121, 1.22], [0.095, 1.27], [0.045, 1.314], [-0.075, 1.314], [-0.138, 1.255], [-0.138, 1.14]];
const CHEEK: V[] = [[-0.06, 1.13], [0.08, 1.13], [0.121, 1.16], [0.121, 1.22], [0.08, 1.262], [-0.09, 1.262], [-0.122, 1.23], [-0.122, 1.16]];
const VISOR: V[] = [[0.03, 1.18], [0.126, 1.165], [0.126, 1.215], [0.104, 1.243], [0.045, 1.243]];
const CHEST: V[] = [[-0.095, 0.845], [0.088, 0.845], [0.1, 0.9], [0.1, 1.01], [0.07, 1.06], [-0.05, 1.075], [-0.085, 1.05], [-0.1, 1.0]];
const FLANK: V[] = [[-0.085, 0.86], [0.08, 0.86], [0.09, 0.91], [0.09, 0.99], [0.06, 1.03], [-0.075, 1.03], [-0.09, 0.99]];
const PACK: V[] = [[-0.225, 0.72], [-0.2, 0.69], [-0.1, 0.69], [-0.1, 1.08], [-0.19, 1.08], [-0.225, 1.045]];
const DECK: V[] = [[-0.07, 0.062], [-0.055, 0.05], [0.27, 0.05], [0.3, 0.08], [0.29, 0.09], [-0.06, 0.09]];
const STEM: V[] = [[0.384, 0.176], [0.42, 0.183], [0.314, 0.775], [0.284, 0.77]];
const CHEVRON: V[] = [[-0.045, 0.985], [0, 0.95], [0.045, 0.985], [0.045, 1.005], [0, 0.97], [-0.045, 1.005]];
const RING: V[] = [[-0.015, 0.05], [-0.015, 0.0725], [0.015, 0.0725], [0.015, 0.05], [-0.015, 0.05]];

/** 🛴️ The wheels as light rings: the annulus in the side view on the wheel bone (it rolls), the tread seen from ahead and above on the frame, the ring as a turned solid. */
function wheels(s: Sheet, level: Scale): void {
  for (const [bone, x] of WHEELS) {
    s.on("elevation").ring(bone, `${bone}-ring`, "cyan", 2.6, [x, 0.0725], 0.0725, level === 500 ? 0.03 : level === 200 ? 0.04 : 0.05);
    s.on("front").strip("frame", `${bone}-tread`, "cyan", 0.5, box(-0.015, 0, 0.015, 0.145));
    s.on("plan").strip("frame", `${bone}-tread`, "cyan", 0.5, box(x - 0.0725, -0.015, x + 0.0725, 0.015));
    s.turned(bone, `${bone}-ring`, "cyan", [x, 0.0725, 0], [0, 0, 1], level === 500 ? [[-0.015, 0.03], [-0.015, 0.0725], [0.015, 0.0725], [0.015, 0.03], [-0.015, 0.03]] : level === 200 ? [[-0.015, 0.04], [-0.015, 0.0725], [0.015, 0.0725], [0.015, 0.04], [-0.015, 0.04]] : RING, { ...tyre, role: "body" });
    if (level > 100) continue;
    s.on("elevation").plate(bone, `${bone}-rotor`, "hull-deep", 2.7, box(x - 0.052, 0.0665, x + 0.052, 0.0785)).disc(bone, `${bone}-hub`, level === 50 ? "magenta" : "hull-deep", 2.8, [x, 0.0725], 0.016);
    s.block(bone, `${bone}-rotor`, "hull-deep", [x - 0.052, 0.0665, -0.008], [x + 0.052, 0.0785, 0.008], tyre).turned(bone, `${bone}-hub`, level === 50 ? "magenta" : "hull-deep", [x, 0.0725, 0], [0, 0, 1], [[-0.02, 0], [-0.02, 0.016], [0.02, 0.016], [0.02, 0]], tyre);
  }
}

/** 🧍️ 1:50 (plate level) and 1:100 (panel level). */
function detailed(s: Sheet, L: Scale): void {
  const fine = L === 50;
  const z = (k: number, f: number, p: number) => [k, f, p] as const;
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    const span = (p: number, q: number): [number, number] => (w > 0 ? [p, q] : [-q, -p]);
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", z(zl, 2, 2), fine ? [[-0.02, 0.06], [0.03, 0.068], [0.25, 0.052], [0.29, 0.042]] : [[-0.02, 0.064], [0.03, 0.068], [0.29, 0.048]], { ...leg, far })
      .lathe(`shank-${side}`, `knee-joint-${side}`, "hull-deep", z(zl - 0.2, 1.8, 1.4), [[-0.025, 0.04], [0.025, 0.04]], { ...leg, far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z(zl + 0.1, 2.1, 1.5), fine ? [[0.02, 0.05], [0.08, 0.054], [0.26, 0.036], [0.28, 0.03]] : [[0.02, 0.052], [0.08, 0.054], [0.28, 0.034]], { ...leg, far })
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", z(zl + 0.4, 2.4, 1), fine ? [[-0.062, 0.012], [0.1, 0.012], [0.1, 0.035], [0.045, 0.075], [0.04, 0.11], [-0.04, 0.11], [-0.062, 0.07]] : [[-0.062, 0], [0.1, 0], [0.1, 0.035], [0.045, 0.075], [0.04, 0.11], [-0.04, 0.11], [-0.062, 0.07]], w * 0.027, w * 0.11, shoe)
      .slab(`toe-${side}`, `toe-${side}`, "hull-deep", z(zl + 0.45, 2.5, 1.1), fine ? [[0.092, 0.012], [0.145, 0.012], [0.158, 0.02], [0.158, 0.03], [0.092, 0.043]] : [[0.092, 0], [0.145, 0], [0.158, 0.014], [0.158, 0.03], [0.092, 0.043]], w * 0.03, w * 0.105, shoe);
    if (fine)
      s.prism(`shank-${side}`, `knee-pad-${side}`, "hull-lift", z(zl + 0.2, 2.2, 1.6), [[-0.035, 0.03], [-0.02, 0.056], [0.03, 0.06], [0.046, 0.044], [0.02, 0.03]], -0.035, 0.035, { ...leg, far })
        .prism(`shank-${side}`, `shin-light-${side}`, "cyan", z(zl + 0.3, 2.3, 1.7), [[0.08, 0.05], [0.08, 0.061], [0.22, 0.046], [0.22, 0.036]], -0.009, 0.009, leg)
        .slab(`foot-${side}`, `sole-${side}`, "magenta", z(zl + 0.5, 2.6, 0.9), box(-0.064, 0, 0.098, 0.012), w * 0.024, w * 0.113, shoe)
        .slab(`toe-${side}`, `toe-sole-${side}`, "magenta", z(zl + 0.55, 2.65, 0.95), box(0.092, 0, 0.154, 0.012), w * 0.027, w * 0.108, shoe);
    s.lathe(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", z(za - 0.2, 3.8, 2.2), [[-0.022, 0.026], [0.024, 0.026]], { far });
    if (fine)
      s.lathe(`arm-${side}`, `arm-${side}`, "hull", z(za, 4, 2.4), [[0.052, 0.04], [0.2, 0.036], [0.215, 0.024]], { far })
        .lathe(`arm-${side}`, `pauldron-${side}`, "hull-lift", z(za + 0.3, 4.3, 5), [[-0.026, 0.026], [-0.004, 0.05], [0.04, 0.05], [0.062, 0.026]], { far })
        .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", z(za + 0.1, 4.1, 2.5), [[0.012, 0.034], [0.06, 0.04], [0.15, 0.032], [0.165, 0.022]], { far })
        .lathe(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", z(za + 0.2, 4.2, 2.6), [[0.07, 0.0415], [0.09, 0.0405]])
        .prism(`hand-${side}`, `hand-${side}`, "hull-deep", z(za + 0.15, 4.15, 2.55), [[-0.008, -0.028], [-0.008, 0.028], [0.045, 0.032], [0.085, 0.028], [0.085, -0.026], [0.05, -0.03]], ...span(-0.016, 0.014), skin)
        .prism(`hand-${side}`, `fingers-${side}`, "hull", z(za + 0.13, 4.13, 2.53), [[0.085, -0.024], [0.085, 0.026], [0.12, 0.022], [0.132, 0], [0.12, -0.02]], ...span(-0.012, 0.01), { ...skin, far });
    else
      s.lathe(`arm-${side}`, `arm-${side}`, "hull", z(za, 4, 5), [[-0.026, 0.026], [-0.004, 0.05], [0.04, 0.05], [0.062, 0.04], [0.215, 0.034]], { far })
        .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", z(za + 0.1, 4.1, 2.5), [[0.012, 0.038], [0.165, 0.03]], { far })
        .lathe(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", z(za + 0.2, 4.2, 2.6), [[0.06, 0.0415], [0.09, 0.0405]])
        .prism(`hand-${side}`, `hand-${side}`, "hull-deep", z(za + 0.15, 4.15, 2.55), [[-0.008, -0.028], [-0.008, 0.028], [0.045, 0.032], [0.115, 0.024], [0.132, 0.004], [0.115, -0.022], [0.05, -0.03]], ...span(-0.016, 0.014), skin);
  }
  s.slab("pelvis", "pelvis", "hull-deep", [3, 1, 3.5], box(-0.095, 0.6, 0.085, 0.735, 0.03), -0.125, 0.125, leg)
    .slab("torso", "abdomen", "hull", [3.2, 3, 3.6], [[-0.085, 0.742], [0.08, 0.742], [0.085, 0.83], [-0.09, 0.83]], -0.1, 0.1)
    .slab("torso", "chest", "hull-lift", [3.5, 3.5, 4], CHEST, -0.078, 0.078)
    .slab("torso", "chest-flank-l", "hull-lift", [3.4, 3.4, 3.9], FLANK, 0.078, 0.118)
    .slab("torso", "chest-flank-r", "hull-lift", [3.4, 3.4, 3.9], FLANK, -0.118, -0.078)
    .slab("torso", "pack", "hull", [3.45, 0.9, 3.8], PACK, -0.085, 0.085, pack)
    .slab("torso", "spine-light", "cyan", [3.7, 0.8, 4.4], box(-0.235, 0.8, -0.222, 0.98), -0.02, 0.02, pack)
    .slab("neck", "neck", "hull-deep", [3.3, 3.1, 4.6], box(-0.04, 1.06, 0.035, 1.13), -0.04, 0.04, skin)
    .slab("head", "helmet", "hull-lift", [4, 6, 6], HELMET, -0.058, 0.058, lid)
    .slab("head", "helmet-cheek-l", "hull-lift", [3.95, 5.9, 5.9], CHEEK, 0.058, 0.097, lid)
    .slab("head", "helmet-cheek-r", "hull-lift", [3.95, 5.9, 5.9], CHEEK, -0.097, -0.058, lid)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], VISOR, -0.083, 0.083, skin);
  s.on("front").strip("torso", "chevron", "magenta", 3.7, CHEVRON);
  s.on("elevation").strip("torso", "chevron", "magenta", 3.7, box(0.08, 0.95, 0.106, 1.005));
  s.on("plan").strip("torso", "chevron", "magenta", 4.4, box(0.088, -0.045, 0.106, 0.045));
  s.fore("torso", "chevron", "magenta", CHEVRON, 0.094, 0.106);
  if (fine) {
    s.slab("head", "helmet-crest", "cyan", [4.3, 6.3, 6.3], [[-0.1, 1.3], [0.03, 1.314], [0.02, 1.326], [-0.09, 1.32]], -0.008, 0.008, lid);
    s.on("front").seam("torso", "chest-seam-l", "cyan", 3.6, [[0.078, 1.03], [0.078, 0.86]]).seam("torso", "chest-seam-r", "cyan", 3.6, [[-0.078, 1.03], [-0.078, 0.86]]);
    s.on("elevation").strip("head", "comm", "magenta", 4.35, octagon(-0.02, 1.2, 0.016)).seam("torso", "pack-seam", "cyan", 3.5, [[-0.215, 0.88], [-0.105, 0.88]]);
    for (const [side, w] of SIDES) s.side("head", `comm-${side}`, "magenta", octagon(-0.02, 1.2, 0.016), w * 0.094, w * 0.103, lid);
  }
  s.slab("frame", "deck", "hull-lift", [2.9, 0.7, 0.7], DECK, -0.06, 0.06, deck)
    .slab("frame", "deck-glow", "cyan", [2.85, 0.6, 0.6], box(-0.04, 0.038, 0.26, 0.05), -0.045, 0.045, deck)
    .slab("frame", "fender", "hull", [2.95, 0.65, 0.75], [[-0.21, 0.115], [-0.185, 0.15], [-0.12, 0.16], [-0.075, 0.125], [-0.06, 0.09], [-0.08, 0.09], [-0.095, 0.115], [-0.125, 0.14], [-0.175, 0.132], [-0.195, 0.105]], -0.02, 0.02, deck)
    .slab("frame", "neck-arm", "hull", [2.8, 0.62, 0.72], [[0.27, 0.05], [0.3, 0.05], [0.345, 0.135], [0.395, 0.15], [0.385, 0.19], [0.325, 0.165], [0.27, 0.09]], -0.02, 0.02, deck)
    .slab("frame", "fork", "hull-deep", [2.5, 0.55, 0.55], [[0.385, 0.176], [0.415, 0.18], [0.435, 0.08], [0.435, 0.065], [0.424, 0.058], [0.41, 0.06], [0.404, 0.0725]], -0.0275, 0.0275, stem)
    .slab("frame", "stem", "hull", [6.4, 0.75, 6.5], STEM, -0.017, 0.017, stem)
    .slab("frame", "stem-light", "cyan", [6.45, 0.76, 6.55], [[0.416, 0.21], [0.427, 0.212], [0.329, 0.75], [0.318, 0.748]], -0.006, 0.006, stem)
    .slab("frame", "t-bar", "hull-deep", [6.5, 0.8, 6.6], octagon(0.2956, 0.78, 0.012), -0.172, 0.172, stem)
    .slab("frame", "grip-l", "hull-lift", [0.9, 0.85, 6.7], octagon(0.2956, 0.78, 0.018), 0.066, 0.168, grip)
    .slab("frame", "grip-r", "hull-lift", [6.6, 0.85, 6.7], octagon(0.2956, 0.78, 0.018), -0.168, -0.066, grip)
    .slab("frame", "bar-light-l", "cyan", [0.95, 0.9, 6.8], octagon(0.2956, 0.78, 0.019), 0.166, 0.176, grip)
    .slab("frame", "bar-light-r", "cyan", [6.7, 0.9, 6.8], octagon(0.2956, 0.78, 0.019), -0.176, -0.166, grip);
  if (fine)
    s.slab("frame", "strut", "hull-deep", [2.4, 0.5, 0.5], [[-0.165, 0.075], [-0.14, 0.095], [-0.03, 0.085], [-0.03, 0.058], [-0.13, 0.056], [-0.156, 0.06]], -0.0275, 0.0275, deck)
      .slab("frame", "clamp", "hull-lift", [6.48, 0.78, 6.58], [[0.33, 0.51], [0.38, 0.519], [0.374, 0.553], [0.324, 0.544]], -0.024, 0.024, stem);
  wheels(s, L);
}

/** 🧍️ 1:200 (module level): one module per rigid group in two navy steps, the helmet the raised part; visor, chest node, stem light and the light rings are the lights. */
function small(s: Sheet): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", [zl, 2, 2], [[-0.02, 0.066], [0.3, 0.048]], { ...leg, far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", [zl + 0.1, 2.1, 1.5], [[0, 0.054], [0.285, 0.036]], { ...leg, far })
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", [zl + 0.4, 2.4, 1], [[-0.062, 0], [0.13, 0], [0.158, 0.026], [0.045, 0.085], [0.04, 0.11], [-0.062, 0.11]], w * 0.027, w * 0.11, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", [za, 4, 5], [[-0.02, 0.05], [0.05, 0.05], [0.22, 0.034]], { far })
      .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull", [za + 0.1, 4.1, 2.5], [[0, 0.038], [0.175, 0.03]], { far })
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", [za + 0.15, 4.15, 2.55], [[-0.008, -0.03], [-0.008, 0.03], [0.1, 0.03], [0.132, 0], [0.1, -0.03]], -0.025, 0.025, skin);
  }
  s.slab("pelvis", "pelvis", "hull-deep", [3, 1, 3.5], box(-0.095, 0.6, 0.085, 0.745, 0.03), -0.125, 0.125, leg)
    .slab("torso", "trunk", "hull", [3.5, 3.5, 4], [[-0.09, 0.742], [0.08, 0.742], [0.1, 0.9], [0.1, 1.02], [0.06, 1.06], [0.035, 1.06], [0.035, 1.12], [-0.04, 1.12], [-0.04, 1.075], [-0.1, 1.05]], -0.118, 0.118)
    .slab("torso", "pack", "hull-deep", [3.45, 0.9, 3.8], [[-0.225, 0.73], [-0.185, 0.69], [-0.1, 0.69], [-0.1, 1.08], [-0.185, 1.08], [-0.225, 1.04]], -0.085, 0.085, pack)
    .slab("torso", "chest-node", "magenta", [3.7, 3.7, 4.4], box(0.08, 0.94, 0.112, 1.0), -0.04, 0.04)
    .slab("head", "helmet", "hull-lift", [4, 6, 6], [[-0.098, 1.085], [0.081, 1.085], [0.121, 1.125], [0.121, 1.274], [0.081, 1.314], [-0.098, 1.314], [-0.138, 1.274], [-0.138, 1.125]], -0.097, 0.097, lid)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(0.04, 1.165, 0.126, 1.245), -0.1, 0.1, skin)
    .slab("frame", "deck", "hull", [2.9, 0.7, 0.7], [[-0.07, 0.04], [0.27, 0.04], [0.3, 0.07], [0.3, 0.09], [-0.07, 0.09]], -0.06, 0.06, deck)
    .slab("frame", "fork", "hull-deep", [2.5, 0.55, 0.55], [[0.27, 0.05], [0.345, 0.135], [0.385, 0.176], [0.42, 0.183], [0.435, 0.065], [0.404, 0.0725], [0.39, 0.13], [0.3, 0.05]], -0.0275, 0.0275, stem)
    .slab("frame", "stem", "hull", [6.4, 0.75, 6.5], [[0.38, 0.176], [0.424, 0.183], [0.318, 0.775], [0.28, 0.77]], -0.02, 0.02, stem)
    .slab("frame", "stem-light", "cyan", [6.45, 0.76, 6.55], [[0.42, 0.21], [0.45, 0.215], [0.352, 0.75], [0.322, 0.745]], -0.015, 0.015, stem)
    .slab("frame", "t-bar", "hull-deep", [6.5, 0.8, 6.6], box(0.275, 0.76, 0.316, 0.8), -0.172, 0.172, stem);
  wheels(s, 200);
}

/** 🧍️ 1:500 (glyph level): helmet with a cyan visor band over a trunk wedge with the pack, two plates per limb, deck, stem stroke and bar, the wheels as cyan annuli. */
function tiny(s: Sheet): void {
  for (const [side, w] of SIDES) {
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", [side === "l" ? 2 : 5, 2, 2], [[-0.02, 0.066], [0.3, 0.05]], leg)
      .lathe(`shank-${side}`, `shank-${side}`, "hull-deep", [side === "l" ? 2.1 : 5.1, 2.1, 1.5], [[0, 0.054], [0.285, 0.04]], leg)
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", [side === "l" ? 2.4 : 5.4, 2.4, 1], [[-0.062, 0], [0.13, 0], [0.158, 0.028], [0.04, 0.11], [-0.062, 0.11]], w * 0.027, w * 0.11, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull-deep", [side === "l" ? 1 : 6, 4, 5], [[-0.02, 0.05], [0.22, 0.038]])
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", [side === "l" ? 1.1 : 6.1, 4.1, 2.5], [[0, 0.04], [0.3, 0.03]]);
  }
  s.slab("pelvis", "pelvis", "hull-deep", [3, 1, 3.5], box(-0.095, 0.6, 0.085, 0.75, 0.03), -0.125, 0.125, leg)
    .slab("torso", "trunk", "hull", [3.5, 3.5, 4], [[-0.225, 0.742], [0.08, 0.742], [0.1, 0.9], [0.1, 1.0], [0.02, 1.08], [-0.145, 1.08], [-0.225, 1.0]], -0.118, 0.118)
    .slab("head", "helmet", "hull", [4, 6, 6], [[-0.058, 1.085], [0.041, 1.085], [0.121, 1.165], [0.121, 1.234], [0.041, 1.314], [-0.058, 1.314], [-0.138, 1.234], [-0.138, 1.165]], -0.097, 0.097, lid)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(0.02, 1.16, 0.125, 1.24), -0.1, 0.1, skin)
    .slab("frame", "deck", "hull-deep", [2.9, 0.7, 0.7], box(-0.07, 0.03, 0.3, 0.1, [0, 0.03, 0, 0]), -0.06, 0.06, deck)
    .slab("frame", "stem", "hull", [6.4, 0.75, 6.5], [[0.3, 0.06], [0.44, 0.07], [0.326, 0.775], [0.27, 0.77]], -0.03, 0.03, stem)
    .slab("frame", "t-bar", "hull-deep", [6.5, 0.8, 6.6], box(0.265, 0.74, 0.326, 0.8), -0.172, 0.172, stem);
  wheels(s, 500);
}

const T = (en: string, de: string) => ({ en, de });
const fifty = a.sheet(50);
detailed(fifty, 50);
fifty.decide(
  {
    essence: T("A small plated rider on a light-ring scooter: a big helmet whose face is a cyan visor under a cyan crest, a stepped chest shell with a magenta chevron, a pack module with a cyan spine light, pauldrons, gauntlets with a light band, knee pads, greaves with a shin light and boots on magenta soles; the scooter is a chamfered deck slab over a cyan under-glow, a fender, a fork and a stem with a cyan light line and clamp, a T-bar with grips and cyan end lights, and two wheels that are cyan light rings with a floating rotor and a magenta hub.", "Eine kleine Fahrerin in Platten auf einem Lichtring-Roller: ein großer Helm, dessen Gesicht ein cyanfarbenes Visier unter einem cyanfarbenen Kamm ist, eine gestufte Brustschale mit magentafarbenem Winkel, ein Rucksackmodul mit cyanfarbenem Rückenlicht, Schulterstücke, Stulpen mit Lichtband, Knieschoner, Beinschienen mit Schienbeinlicht und Stiefel auf magentafarbenen Sohlen; der Roller ist eine gefaste Deckplatte über cyanfarbenem Unterlicht, ein Schutzblech, eine Gabel und eine Lenkstange mit cyanfarbener Lichtlinie und Klemme, ein T-Lenker mit Griffen und cyanfarbenen Endlichtern und zwei Räder als cyanfarbene Lichtringe mit schwebendem Rotor und magentafarbener Nabe."),
    proportions: T("Stature 1.31 m with the helmet, the measured joints of an eight-year-old; deck 0.37 m long and 0.12 m wide, wheels 0.145 m, T-bar 0.78 m high and 0.34 m wide; every edge straight, round sections octagons, true circles only for the light rings and hubs.", "Körperhöhe 1,31 m mit Helm, die gemessenen Gelenke einer Achtjährigen; Deck 0,37 m lang und 0,12 m breit, Räder 0,145 m, T-Lenker 0,78 m hoch und 0,34 m breit; jede Kante gerade, runde Querschnitte Achtecke, echte Kreise nur für Lichtringe und Naben."),
    simplified: T("Every part of the rider is a turned or prismatic solid on its bone so the crouch reads in all views; trunk and helmet are plates pushed across in steps; the hand is palm and finger block; the scooter is plates pushed across the frame, tubes are octagons.", "Jedes Teil der Fahrerin ist ein Dreh- oder Prismenkörper auf seinem Knochen, damit die Hocke in allen Ansichten stimmt; Rumpf und Helm sind gestuft quer geschobene Platten; die Hand ist Handfläche und Fingerblock; der Roller besteht aus quer geschobenen Platten, Rohre sind Achtecke."),
    omitted: T("Face, hair, helmet straps and vents, zip, backpack straps, laces, griptape, brake pad, axles, hinge pin, clamp lever.", "Gesicht, Haar, Helmriemen und Lüftungen, Reißverschluss, Rucksackgurte, Schnürsenkel, Griptape, Bremsklotz, Achsen, Gelenkbolzen, Klemmhebel."),
  },
  {
    essence: T("The same rider and scooter as a body: octagonal limb shells with open joints, knee pads, proud lights, a stepped chest with chevron, pack with spine light, a stepped helmet with visor, crest and comm nodes; deck slab over its glow strip, fender, rear strut, neck arm, fork, stem with light line and clamp, octagonal T-bar with grips and end lights, turned light rings with rotor bars and magenta hubs.", "Dieselbe Fahrerin und derselbe Roller als Körper: achteckige Gliederschalen mit offenen Gelenken, Knieschoner, vorstehende Lichter, eine gestufte Brust mit Winkel, Rucksack mit Rückenlicht, ein gestufter Helm mit Visier, Kamm und Funkknoten; Deckplatte über ihrem Lichtstreifen, Schutzblech, hintere Strebe, Halsarm, Gabel, Lenkstange mit Lichtlinie und Klemme, achteckiger T-Lenker mit Griffen und Endlichtern, gedrehte Lichtringe mit Rotorstegen und magentafarbenen Naben."),
    proportions: T("Extents of the measured body at rest; wheels stand on the ground.", "Ausmaße des gemessenen Körpers in Ruhe; die Räder stehen auf dem Boden."),
    simplified: T("One rigid shell per bone; the fork is one plate across both legs.", "Eine starre Schale je Knochen; die Gabel ist eine Platte über beide Holme."),
    omitted: T("Seam lines without volume, face, single fingers, small hardware.", "Fugenlinien ohne Volumen, Gesicht, einzelne Finger, Kleinteile."),
  },
);
const hundred = a.sheet(100);
detailed(hundred, 100);
hundred.decide(
  {
    essence: T("Rider and scooter in panels: limb shells with open knee and elbow, wedge hands, the stepped chest with chevron, pack with spine light, visor helmet; deck over its glow, fender, neck arm, fork, stem with light line, T-bar with grips and end lights, light rings with rotor and dark hub.", "Fahrerin und Roller in Paneelen: Gliederschalen mit offenem Knie und Ellbogen, Keilhände, die gestufte Brust mit Winkel, Rucksack mit Rückenlicht, Visierhelm; Deck über seinem Licht, Schutzblech, Halsarm, Gabel, Lenkstange mit Lichtlinie, T-Lenker mit Griffen und Endlichtern, Lichtringe mit Rotor und dunkler Nabe."),
    proportions: T("Joints and extents of 1:50.", "Gelenke und Ausmaße von 1:50."),
    simplified: T("Pauldron and upper arm, palm and fingers are merged; the shells have one taper; boots stand without soles.", "Schulterstück und Oberarm, Handfläche und Finger sind zusammengefasst; die Schalen haben eine Verjüngung; Stiefel ohne Sohlen."),
    omitted: T("Knee pads, shin lights, soles, crest, comm nodes, seams, rear strut, clamp, magenta hubs.", "Knieschoner, Schienbeinlichter, Sohlen, Kamm, Funkknoten, Fugen, hintere Strebe, Klemme, magentafarbene Naben."),
  },
  {
    essence: T("The 1:100 body: one shell per limb segment, stepped chest and helmet, pack, wedge hands; deck, glow strip, fender, neck arm, fork, stem with light, T-bar, rings with rotor and hub.", "Der 1:100-Körper: eine Schale je Gliedsegment, gestufte Brust und Helm, Rucksack, Keilhände; Deck, Lichtstreifen, Schutzblech, Halsarm, Gabel, Lenkstange mit Licht, T-Lenker, Ringe mit Rotor und Nabe."),
    proportions: T("Extents of the 1:50 body.", "Ausmaße des 1:50-Körpers."),
    simplified: T("Shells with one taper each.", "Schalen mit je einer Verjüngung."),
    omitted: T("Knee pads, small lights, comm nodes, strut, clamp.", "Knieschoner, kleine Lichter, Funkknoten, Strebe, Klemme."),
  },
);
const twoHundred = a.sheet(200);
small(twoHundred);
twoHundred.decide(
  {
    essence: T("Rider and scooter in modules: tapered limbs, boot wedges, block hands, pelvis, one trunk wedge with a magenta chest node and the dark pack behind it, the raised helmet with a cyan visor band; deck, fork arm, stem with a cyan light, T-bar and two open cyan light rings.", "Fahrerin und Roller in Modulen: verjüngte Glieder, Stiefelkeile, Blockhände, Becken, ein Rumpfkeil mit magentafarbenem Brustknoten und dem dunklen Rucksack dahinter, der erhabene Helm mit cyanfarbenem Visierband; Deck, Gabelarm, Lenkstange mit cyanfarbenem Licht, T-Lenker und zwei offene cyanfarbene Lichtringe."),
    proportions: T("Measured joints and extents; visor band 80 mm, stem light 30 mm, ring width 33 mm so they print.", "Gemessene Gelenke und Ausmaße; Visierband 80 mm, Stangenlicht 30 mm, Ringbreite 33 mm, damit sie drucken."),
    simplified: T("Abdomen, chest and neck are one wedge, boot and toe one wedge, neck arm and fork one plate, two navy steps only.", "Bauch, Brust und Hals sind ein Keil, Stiefel und Zehe ein Keil, Halsarm und Gabel eine Platte, nur zwei Marinestufen."),
    omitted: T("Open joints, pauldrons, gauntlet bands, spine light, fender, grips, end lights, rotors, hubs, under-glow.", "Offene Gelenke, Schulterstücke, Stulpenbänder, Rückenlicht, Schutzblech, Griffe, Endlichter, Rotoren, Naben, Unterlicht."),
  },
  {
    essence: T("The 1:200 body: tapered octagonal limbs, boot wedges, pelvis, trunk wedge with proud chest node, pack, helmet block with visor band; deck slab, fork plate, stem with proud light, T-bar, turned rings.", "Der 1:200-Körper: verjüngte achteckige Glieder, Stiefelkeile, Becken, Rumpfkeil mit vorstehendem Brustknoten, Rucksack, Helmblock mit Visierband; Deckplatte, Gabelplatte, Lenkstange mit vorstehendem Licht, T-Lenker, gedrehte Ringe."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per module.", "Ein Körper je Modul."),
    omitted: T("Joints, fingers, small lights, hardware.", "Gelenke, Finger, kleine Lichter, Kleinteile."),
  },
);
const fiveHundred = a.sheet(500);
tiny(fiveHundred);
fiveHundred.decide(
  {
    essence: T("A 2.6 mm navy glyph on two cyan rings: helmet octagon with a cyan visor band, a trunk wedge that includes the pack, two plates per limb, a deck plate, a stem stroke and a bar, the wheels as cyan annuli.", "Eine 2,6 mm große marineblaue Glyphe auf zwei cyanfarbenen Ringen: Helmachteck mit cyanfarbenem Visierband, ein Rumpfkeil samt Rucksack, zwei Platten je Glied, eine Deckplatte, ein Stangenstrich und ein Lenker, die Räder als cyanfarbene Kreisringe."),
    proportions: T("Measured stature and extents; deck 70 mm thick, stem 60 mm wide, ring width 43 mm so they print.", "Gemessene Körperhöhe und Ausmaße; Deck 70 mm dick, Stange 60 mm breit, Ringbreite 43 mm, damit sie drucken."),
    simplified: T("Pack and trunk are one wedge, forearm and hand one plate, fork and stem one stroke.", "Rucksack und Rumpf sind ein Keil, Unterarm und Hand eine Platte, Gabel und Stange ein Strich."),
    omitted: T("Magenta, joints, hands, every light but visor band and rings.", "Magenta, Gelenke, Hände, jedes Licht außer Visierband und Ringen."),
  },
  {
    essence: T("The 1:500 body: helmet block with visor band, trunk wedge, pelvis, tapered limbs, boot wedges, deck, stem, bar and two turned rings.", "Der 1:500-Körper: Helmblock mit Visierband, Rumpfkeil, Becken, verjüngte Glieder, Stiefelkeile, Deck, Stange, Lenker und zwei gedrehte Ringe."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per plate of the drawing.", "Ein Körper je Platte der Zeichnung."),
    omitted: T("Everything below 0.06 m.", "Alles unter 0,06 m."),
  },
);
const helmetSections = {
  50: [0.009,0.75,[-0.08,0.075],[-0.032,0.129],[0.058,0.13],[0.104,0.104],[0.149,0.056]],
  100: [0.009,0.75,[-0.08,0.068],[-0.023,0.129],[0.067,0.129],[0.112,0.096],[0.149,0.057]],
  200: [0.009,0.75,[-0.08,0.062],[-0.013,0.129],[0.085,0.127],[0.149,0.054]],
  500: [0.009,0.76,[-0.08,0.048],[0.001,0.129],[0.071,0.128],[0.149,0.05]],
} as const;
const chestSections = {
  50: [0,1.19,[0.123,0.067],[0.169,0.098],[0.277,0.1],[0.323,0.078],[0.353,0.045]],
  100: [0,1.19,[0.12,0.064],[0.182,0.1],[0.283,0.099],[0.333,0.069],[0.353,0.044]],
  200: [0,1.19,[0.02,0.065],[0.096,0.095],[0.275,0.1],[0.353,0.045]],
  500: [0.053,0.82,[0.02,0.087],[0.119,0.149],[0.268,0.146],[0.358,0.075]],
} as const;
for(const sheet of a.sheets){
  panel(sheet, "helmet", helmetSections[sheet.scale]);
  panel(sheet, sheet.scale <= 100 ? "chest" : "trunk", chestSections[sheet.scale]);
}
a.write(T("Drawn and modelled by hand for the futuristic style on the rig of the asset at four scales; the rider is turned and prismatic solids on her bones, the scooter plates pushed across the frame, the wheels light rings on the wheel bones so they roll.", "Von Hand für den futuristischen Stil auf dem Rig des Assets in vier Maßstäben gezeichnet und modelliert; die Fahrerin besteht aus Dreh- und Prismenkörpern auf ihren Knochen, der Roller aus quer über den Rahmen geschobenen Platten, die Räder sind Lichtringe auf den Radknochen, damit sie rollen."));
