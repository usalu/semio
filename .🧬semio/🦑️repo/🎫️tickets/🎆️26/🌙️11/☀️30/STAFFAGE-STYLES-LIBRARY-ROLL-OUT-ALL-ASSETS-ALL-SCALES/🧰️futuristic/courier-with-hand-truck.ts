/** 📦️ The courier with a hand truck, handcrafted futuristic at 1:50, 1:100, 1:200 and 1:500: a plated courier with a peaked cap helmet over a cyan visor, a hi-vis chest band and cargo pockets, pushing a hand truck of octagonal rails with a cyan light line on two cyan light-ring wheels with magenta hubs, loaded with hologram crates in two teals whose top crate hovers clear of the stack. `bun courier-with-hand-truck.ts` writes the rendition.
 * Every part is one solid on its bone, drawn and modelled from the same numbers: turned limbs, plates pushed across the trunk in steps, the truck and the crates written in the leaning frame of their bones.
 */
import { Atelier, box, octagon } from "./🧰️bench-b.ts";
import { panel } from "./figure-panels.ts";
import type { Scale, Sheet, V } from "./🧰️bench-b.ts";

const a = new Atelier("👤️humans/courier-with-hand-truck", { "hull-deep": "cotton-workwear", hull: "cotton-workwear", "hull-lift": "hivis-softshell", holo: "cardboard", visor: "cardboard", cyan: "hivis-softshell", magenta: "hivis-softshell", glow: "hivis-softshell" });
const shoe = { material: "leather-work-boot" }, cap = { material: "wool-cap" }, skin = { material: "skin" }, glove = { material: "fabric-glove" }, tube = { material: "steel-tube" }, tyre = { material: "tyre-rubber" }, crate = { material: "cardboard", role: "body" } as const;
const SIDES = [["l", 1], ["r", -1]] as const;
const CAP: V[] = [[-0.07, 1.575], [0.08, 1.575], [0.12, 1.615], [0.12, 1.72], [0.189, 1.72], [0.189, 1.733], [0.11, 1.775], [0.06, 1.82], [-0.04, 1.82], [-0.086, 1.775], [-0.086, 1.6]];
const CAP_SIDE: V[] = [[-0.06, 1.61], [0.09, 1.61], [0.12, 1.64], [0.12, 1.72], [0.15, 1.72], [0.15, 1.733], [0.09, 1.765], [-0.06, 1.765], [-0.08, 1.74], [-0.08, 1.64]];
const CHEST: V[] = [[-0.135, 1.235], [0.13, 1.235], [0.144, 1.31], [0.144, 1.46], [0.1, 1.53], [-0.07, 1.545], [-0.12, 1.52], [-0.137, 1.46]];
const FLANK: V[] = [[-0.125, 1.25], [0.12, 1.25], [0.132, 1.32], [0.132, 1.44], [0.09, 1.495], [-0.11, 1.495], [-0.128, 1.44]];
const CHEVRON: V[] = [[-0.07, 1.44], [0, 1.39], [0.07, 1.44], [0.07, 1.467], [0, 1.417], [-0.07, 1.467]];
const RING: V[] = [[-0.0425, 0.095], [-0.0425, 0.13], [0.0425, 0.13], [0.0425, 0.095], [-0.0425, 0.095]];

/** 🛒️ The hand truck in the leaning frame of its bone (u up the rails, v towards the courier) and its two light-ring wheels on the axle bone. */
function truck(s: Sheet, level: Scale): void {
  const thick = level >= 200;
  for (const [side, w] of SIDES) {
    const span = (p: number, q: number): [number, number] => (w > 0 ? [p, q] : [-q, -p]);
    s.prism("hand-truck", `rail-${side}`, level === 500 ? "hull-deep" : "hull", [7.3, 8.7, 7.3], thick ? box(-0.118, -0.16, 0.9615, -0.12) : box(-0.118, -0.1535, 0.9615, -0.1265), ...span(thick ? 0.12 : 0.133, 0.16), tube);
    if (level < 500) s.prism("hand-truck", `gusset-${side}`, "hull-deep", [7.2, 8.65, 7.2], [[-0.105, -0.14], [0.17, -0.14], [0.012, 0.012], [-0.012, 0.012]], ...span(0.159, 0.181), tube);
    if (level <= 100) s.prism("hand-truck", `rail-light-${side}`, "cyan", [7.35, 8.72, 7.35], level === 50 ? box(0.25, -0.1595, 0.7, -0.1535) : box(0.25, -0.1635, 0.7, -0.1535), ...span(0.139, 0.154), tube);
    s.on("elevation").ring("truck-lift", `wheel-ring-${side}`, "cyan", w > 0 ? 0.6 : 7.6, [0.95, 0.13], 0.13, level === 500 ? 0.05 : level === 200 ? 0.08 : 0.095);
    s.on("front").strip("truck-lift", `wheel-tread-${side}`, "cyan", 8.5, w > 0 ? box(0.2, 0, 0.285, 0.26, 0.02) : box(-0.285, 0, -0.2, 0.26, 0.02));
    s.on("plan").strip("truck-lift", `wheel-tread-${side}`, "cyan", 0.5, w > 0 ? box(0.82, 0.2, 1.08, 0.285, 0.02) : box(0.82, -0.285, 1.08, -0.2, 0.02));
    s.turned("truck-lift", `wheel-ring-${side}`, "cyan", [0.95, 0.13, w * 0.2425], [0, 0, 1], level === 500 ? [[-0.0425, 0.05], [-0.0425, 0.13], [0.0425, 0.13], [0.0425, 0.05], [-0.0425, 0.05]] : level === 200 ? [[-0.0425, 0.08], [-0.0425, 0.13], [0.0425, 0.13], [0.0425, 0.08], [-0.0425, 0.08]] : RING, { ...tyre, role: "body" });
    if (level <= 100) {
      s.on("elevation").plate("truck-lift", `wheel-rotor-${side}`, "hull-deep", w > 0 ? 0.65 : 7.65, box(0.85, 0.118, 1.05, 0.142)).disc("truck-lift", `wheel-hub-${side}`, level === 50 ? "magenta" : "hull-deep", w > 0 ? 0.7 : 7.7, [0.95, 0.13], 0.03);
      s.block("truck-lift", `wheel-rotor-${side}`, "hull-deep", [0.85, 0.118, w * 0.2425 - 0.012], [1.05, 0.142, w * 0.2425 + 0.012], tyre).turned("truck-lift", `wheel-hub-${side}`, level === 50 ? "magenta" : "hull-deep", [0.95, 0.13, w * 0.2425], [0, 0, 1], [[-0.048, 0], [-0.048, 0.03], [0.048, 0.03], [0.048, 0]], tyre);
    }
  }
  s.prism("hand-truck", "handle", level === 500 ? "hull-deep" : "hull", [7.4, 8.75, 7.4], thick ? box(0.94, -0.16, 1.02, -0.12) : box(0.9615, -0.1535, 1.02, -0.1265), -0.16, 0.16, tube)
    .prism("hand-truck", "toe-plate", level >= 200 ? "hull-deep" : "hull-lift", [7.1, 8.6, 7.1], level === 500 ? [[-0.16, -0.12], [-0.16, -0.404], [-0.1, -0.404], [-0.1, -0.12]] : thick ? [[-0.15, -0.12], [-0.15, -0.404], [-0.11, -0.404], [-0.11, -0.12]] : [[-0.132, -0.12], [-0.132, -0.404], [-0.118, -0.404], [-0.118, -0.12]], -0.16, 0.16, tube);
  if (level < 500) {
    s.on("front").plate("truck-lift", "axle", "hull-deep", 8.4, box(-0.2, 0.118, 0.2, 0.142));
    s.on("plan").plate("truck-lift", "axle", "hull-deep", 0.4, box(0.938, -0.2, 0.962, 0.2));
    s.on("elevation").plate("truck-lift", "axle", "hull-deep", 0.4, octagon(0.95, 0.13, 0.012));
    s.block("truck-lift", "axle", "hull-deep", [0.938, 0.118, -0.2], [0.962, 0.142, 0.2], tube);
  }
  if (level === 50) s.prism("hand-truck", "brace-0", "hull-deep", [7.25, 8.68, 7.25], box(0.19, -0.15, 0.21, -0.13), -0.133, 0.133, tube).prism("hand-truck", "brace-1", "hull-deep", [7.25, 8.68, 7.25], box(0.6, -0.15, 0.62, -0.13), -0.133, 0.133, tube);
  if (level === 500) {
    s.prism("parcels", "crates", "holo", [7.5, 8.9, 7.5], [[-0.1, -0.5615], [-0.1, -0.16], [0.8117, -0.16], [0.8117, -0.4453], [0.578, -0.4453], [0.578, -0.5215], [0.278, -0.5215], [0.278, -0.5615]], -0.2, 0.2, crate);
    return;
  }
  const gap = level === 200 ? 0.06 : level === 100 ? 0.04 : 0.03;
  s.prism("parcels", "crate-a", "holo", [7.5, 8.9, 7.5], level === 200 ? box(-0.11, -0.5615, 0.278, -0.16) : box(-0.118, -0.5615, 0.278, -0.1535, 0.02), -0.23, 0.23, crate)
    .prism("parcels", "crate-b", "visor", [7.51, 8.91, 7.51], level === 200 ? box(0.278, -0.5215, 0.578, -0.16) : box(0.29, -0.5215, 0.578, -0.1535, 0.02), -0.2, 0.2, crate)
    .prism("parcels", "crate-c", "holo", [7.52, 8.92, 7.52], level === 200 ? box(0.578 + gap, -0.4453, 0.8117 + gap, -0.16) : box(0.578 + gap, -0.4453, 0.8117 + gap, -0.1535, 0.02), -0.18, 0.18, crate);
  if (level <= 100) s.prism("parcels", "strap-a", "cyan", [7.55, 8.85, 7.45], level === 50 ? box(0.06, -0.5665, 0.1, -0.1535) : box(0.05, -0.5715, 0.11, -0.1535), -0.235, 0.235, { material: "cardboard" });
  if (level === 50) s.prism("parcels", "strap-b", "cyan", [7.56, 8.86, 7.46], box(0.415, -0.5265, 0.455, -0.1535), -0.205, 0.205, { material: "cardboard" });
}

/** 🧍️ 1:50 (plate level) and 1:100 (panel level). */
function detailed(s: Sheet, L: Scale): void {
  const fine = L === 50;
  const z = (k: number, f: number, p: number) => [k, f, p] as const;
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    const span = (p: number, q: number): [number, number] => (w > 0 ? [p, q] : [-q, -p]);
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", z(zl, 2, 2), fine ? [[-0.02, 0.09], [0.03, 0.1], [0.32, 0.082], [0.42, 0.066]] : [[-0.02, 0.095], [0.03, 0.1], [0.42, 0.07]], { far })
      .lathe(`shank-${side}`, `knee-joint-${side}`, "hull-deep", z(zl - 0.2, 1.8, 1.4), [[-0.03, 0.054], [0.03, 0.054]], { far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z(zl + 0.1, 2.1, 1.5), fine ? [[0.03, 0.068], [0.1, 0.076], [0.31, 0.058], [0.345, 0.048]] : [[0.03, 0.072], [0.1, 0.076], [0.345, 0.052]], { far })
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", z(zl + 0.4, 2.4, 1), fine ? [[-0.069, 0.014], [0.185, 0.014], [0.185, 0.055], [0.09, 0.105], [0.075, 0.148], [-0.055, 0.148], [-0.069, 0.09]] : [[-0.069, 0], [0.185, 0], [0.185, 0.055], [0.09, 0.105], [0.075, 0.148], [-0.055, 0.148], [-0.069, 0.09]], w * 0.043, w * 0.154, shoe)
      .slab(`toe-${side}`, `toe-${side}`, "hull-deep", z(zl + 0.45, 2.5, 1.1), fine ? [[0.18, 0.014], [0.24, 0.014], [0.255, 0.028], [0.255, 0.05], [0.18, 0.074]] : [[0.18, 0], [0.24, 0], [0.255, 0.016], [0.255, 0.05], [0.18, 0.074]], w * 0.045, w * 0.152, shoe);
    if (fine)
      s.prism(`thigh-${side}`, `pocket-${side}`, "hull-lift", z(zl + 0.05, 2.05, 2.05), [[0.15, -0.04], [0.15, 0.04], [0.27, 0.04], [0.28, 0.03], [0.28, -0.03], [0.27, -0.04]], ...span(0.076, 0.104), { far })
        .prism(`shank-${side}`, `shin-light-${side}`, "cyan", z(zl + 0.3, 2.3, 1.7), [[0.11, 0.07], [0.11, 0.084], [0.3, 0.064], [0.3, 0.05]], -0.011, 0.011)
        .slab(`foot-${side}`, `sole-${side}`, "magenta", z(zl + 0.5, 2.6, 0.9), box(-0.071, 0, 0.183, 0.016), w * 0.039, w * 0.158, shoe)
        .slab(`toe-${side}`, `toe-sole-${side}`, "magenta", z(zl + 0.55, 2.65, 0.95), box(0.18, 0, 0.25, 0.016), w * 0.041, w * 0.156, shoe);
    s.lathe(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", z(za - 0.2, 3.8, 2.2), [[-0.03, 0.034], [0.034, 0.034]], { far });
    if (fine)
      s.lathe(`arm-${side}`, `arm-${side}`, "hull", z(za, 4, 2.4), [[0.07, 0.056], [0.3, 0.05], [0.32, 0.034]], { far })
        .lathe(`arm-${side}`, `pauldron-${side}`, "hull-lift", z(za + 0.3, 4.3, 5), [[-0.034, 0.034], [-0.006, 0.066], [0.054, 0.066], [0.082, 0.034]], { far })
        .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", z(za + 0.1, 4.1, 2.5), [[0.016, 0.046], [0.085, 0.052], [0.225, 0.044], [0.245, 0.032]], { far })
        .lathe(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", z(za + 0.2, 4.2, 2.6), [[0.1, 0.0535], [0.13, 0.0525]])
        .prism(`hand-${side}`, `palm-${side}`, "hull-deep", z(za + 0.15, 4.15, 2.55), [[-0.012, -0.022], [-0.012, 0.022], [0.095, 0.02], [0.095, -0.018]], -0.04, 0.04, glove)
        .prism(`middle-proximal-${side}`, `fingers-${side}`, "hull", z(za + 0.13, 4.13, 2.53), [[0, -0.012], [0, 0.012], [0.07, 0.01], [0.07, -0.01]], ...span(-0.025, 0.045), { ...glove, far })
        .prism(`thumb-proximal-${side}`, `thumb-${side}`, "hull", z(za + 0.12, 4.12, 2.52), [[0, -0.011], [0, 0.011], [0.06, 0.008], [0.06, -0.008]], -0.011, 0.011, { ...glove, far });
    else
      s.lathe(`arm-${side}`, `arm-${side}`, "hull", z(za, 4, 5), [[-0.034, 0.034], [-0.006, 0.066], [0.054, 0.066], [0.082, 0.054], [0.32, 0.048]], { far })
        .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", z(za + 0.1, 4.1, 2.5), [[0.016, 0.05], [0.245, 0.04]], { far })
        .lathe(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", z(za + 0.2, 4.2, 2.6), [[0.1, 0.0535], [0.14, 0.0525]])
        .prism(`hand-${side}`, `palm-${side}`, "hull-deep", z(za + 0.15, 4.15, 2.55), [[-0.012, -0.024], [-0.012, 0.024], [0.1, 0.024], [0.13, 0.0], [0.1, -0.024]], -0.04, 0.04, glove);
  }
  s.slab("pelvis", "pelvis", "hull-deep", [3, 1, 3.5], box(-0.129, 0.865, 0.113, 1.07, 0.04), -0.17, 0.17)
    .slab("torso", "abdomen", "hull", [3.2, 3, 3.6], [[-0.125, 1.08], [0.12, 1.08], [0.128, 1.22], [-0.13, 1.22]], -0.165, 0.165)
    .slab("torso", "chest", "hull-lift", [3.5, 3.5, 4], CHEST, -0.12, 0.12)
    .slab("torso", "chest-flank-l", "hull-lift", [3.4, 3.4, 3.9], FLANK, 0.12, 0.2)
    .slab("torso", "chest-flank-r", "hull-lift", [3.4, 3.4, 3.9], FLANK, -0.2, -0.12)
    .slab("torso", "jacket-band", "cyan", [3.55, 3.55, 3.95], box(-0.141, 1.3, 0.148, fine ? 1.335 : 1.345), -0.204, 0.204)
    .slab("neck", "neck", "hull-deep", [3.3, 3.1, 4.6], [[-0.06, 1.53], [0.04, 1.53], [0.055, 1.64], [-0.045, 1.64]], -0.05, 0.05, skin)
    .slab("head", "cap", "hull-lift", [4, 6, 6], CAP, -0.05, 0.05, cap)
    .slab("head", "cap-l", "hull-lift", [3.95, 5.9, 5.9], CAP_SIDE, 0.05, 0.087, cap)
    .slab("head", "cap-r", "hull-lift", [3.95, 5.9, 5.9], CAP_SIDE, -0.087, -0.05, cap)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], [[0.03, 1.65], [0.125, 1.635], [0.125, 1.705], [0.045, 1.705]], -0.075, 0.075, skin);
  s.on("front").strip("torso", "chevron", "magenta", 3.7, CHEVRON);
  s.on("elevation").strip("torso", "chevron", "magenta", 3.7, box(0.12, 1.39, 0.152, 1.467));
  s.on("plan").strip("torso", "chevron", "magenta", 4.4, box(0.13, -0.07, 0.152, 0.07));
  s.fore("torso", "chevron", "magenta", CHEVRON, 0.14, 0.152);
  if (fine) {
    s.on("front").seam("torso", "chest-seam-l", "cyan", 3.6, [[0.12, 1.495], [0.12, 1.35]]).seam("torso", "chest-seam-r", "cyan", 3.6, [[-0.12, 1.495], [-0.12, 1.35]]);
    s.on("elevation").strip("head", "comm", "magenta", 4.35, octagon(-0.01, 1.68, 0.018));
    for (const [side, w] of SIDES) s.side("head", `comm-${side}`, "magenta", octagon(-0.01, 1.68, 0.018), w * 0.084, w * 0.094, cap);
  }
  truck(s, L);
}

/** 🧍️ 1:200 (module level). */
function small(s: Sheet): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", [zl, 2, 2], [[-0.02, 0.096], [0.44, 0.066]], { far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", [zl + 0.1, 2.1, 1.5], [[0, 0.074], [0.35, 0.052]], { far })
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", [zl + 0.4, 2.4, 1], [[-0.069, 0], [0.215, 0], [0.255, 0.04], [0.255, 0.06], [0.09, 0.11], [0.075, 0.148], [-0.069, 0.148]], w * 0.043, w * 0.154, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", [za, 4, 5], [[-0.03, 0.064], [0.07, 0.064], [0.33, 0.046]], { far })
      .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull", [za + 0.1, 4.1, 2.5], [[0, 0.05], [0.255, 0.04]], { far })
      .prism(`hand-${side}`, `palm-${side}`, "hull-deep", [za + 0.15, 4.15, 2.55], [[-0.012, -0.03], [-0.012, 0.03], [0.1, 0.03], [0.13, 0], [0.1, -0.03]], -0.045, 0.045, glove);
  }
  s.slab("pelvis", "pelvis", "hull-deep", [3, 1, 3.5], box(-0.129, 0.865, 0.113, 1.08, 0.04), -0.17, 0.17)
    .slab("torso", "trunk", "hull", [3.5, 3.5, 4], [[-0.13, 1.08], [0.12, 1.08], [0.144, 1.31], [0.144, 1.49], [0.094, 1.54], [0.04, 1.54], [0.05, 1.63], [-0.045, 1.63], [-0.06, 1.545], [-0.097, 1.545], [-0.137, 1.505], [-0.137, 1.3]], -0.2, 0.2)
    .slab("torso", "jacket-band", "cyan", [3.55, 3.55, 3.95], box(-0.145, 1.29, 0.152, 1.34), -0.208, 0.208)
    .slab("torso", "chest-node", "magenta", [3.7, 3.7, 4.4], box(0.12, 1.4, 0.154, 1.47), -0.06, 0.06)
    .slab("head", "cap", "hull-lift", [4, 6, 6], [[-0.046, 1.575], [0.08, 1.575], [0.12, 1.615], [0.12, 1.71], [0.189, 1.71], [0.189, 1.74], [0.08, 1.82], [-0.046, 1.82], [-0.086, 1.78], [-0.086, 1.615]], -0.087, 0.087, cap)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(0.035, 1.63, 0.125, 1.71), -0.09, 0.09, skin);
  truck(s, 200);
}

/** 🧍️ 1:500 (glyph level). */
function tiny(s: Sheet): void {
  for (const [side, w] of SIDES) {
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", [side === "l" ? 2 : 5, 2, 2], [[-0.02, 0.096], [0.44, 0.068]])
      .lathe(`shank-${side}`, `shank-${side}`, "hull-deep", [side === "l" ? 2.1 : 5.1, 2.1, 1.5], [[0, 0.074], [0.35, 0.054]])
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", [side === "l" ? 2.4 : 5.4, 2.4, 1], [[-0.069, 0], [0.21, 0], [0.255, 0.045], [0.255, 0.06], [0.075, 0.148], [-0.069, 0.148]], w * 0.043, w * 0.154, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull-deep", [side === "l" ? 1 : 6, 4, 5], [[-0.03, 0.064], [0.33, 0.05]])
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", [side === "l" ? 1.1 : 6.1, 4.1, 2.5], [[0, 0.05], [0.4, 0.04]]);
  }
  s.slab("torso", "trunk", "hull", [3.5, 3.5, 4], [[-0.129, 0.865], [0.113, 0.865], [0.144, 1.31], [0.144, 1.45], [0.044, 1.55], [-0.037, 1.55], [-0.137, 1.45], [-0.137, 1.2]], -0.2, 0.2)
    .slab("head", "cap", "hull", [4, 6, 6], [[-0.016, 1.575], [0.05, 1.575], [0.12, 1.645], [0.12, 1.71], [0.189, 1.71], [0.189, 1.74], [0.07, 1.82], [-0.016, 1.82], [-0.086, 1.75], [-0.086, 1.645]], -0.087, 0.087, cap)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(0.02, 1.625, 0.124, 1.705), -0.09, 0.09, skin);
  truck(s, 500);
}

const T = (en: string, de: string) => ({ en, de });
const fifty = a.sheet(50);
detailed(fifty, 50);
fifty.decide(
  {
    essence: T("A plated courier pushing a light-ring hand truck: thigh shells with raised cargo pockets, greaves with a shin light, work boots on magenta soles, a stepped hi-vis chest shell with a cyan light band and a magenta chevron, pauldrons, gauntlets with a light band, gloved hands of palm, finger block and thumb, a cap helmet with a peak over a cyan visor; the truck is two octagonal rails with a cyan light line, gusset plates, braces, a handle bar and a raised toe plate on two cyan light rings with rotor and magenta hub; the load is three hologram crates in two teals with cyan straps, the top crate hovering clear of the stack.", "Ein Kurier in Platten schiebt eine Lichtring-Sackkarre: Oberschenkelschalen mit erhabenen Cargotaschen, Beinschienen mit Schienbeinlicht, Arbeitsstiefel auf magentafarbenen Sohlen, eine gestufte Warnschutz-Brustschale mit cyanfarbenem Lichtband und magentafarbenem Winkel, Schulterstücke, Stulpen mit Lichtband, Handschuhhände aus Handfläche, Fingerblock und Daumen, ein Kappenhelm mit Schirm über einem cyanfarbenen Visier; die Karre besteht aus zwei achteckigen Holmen mit cyanfarbener Lichtlinie, Knotenblechen, Streben, Griffstange und erhabener Schaufel auf zwei cyanfarbenen Lichtringen mit Rotor und magentafarbener Nabe; die Ladung sind drei Hologrammkisten in zwei Petroltönen mit cyanfarbenen Bändern, die oberste schwebt frei über dem Stapel."),
    proportions: T("Stature 1.82 m to the cap, 0.5 m over the pauldrons, the measured joints; the truck is 1.14 m along its rails and 0.57 m over the wheels of 0.26 m, leaning at 45 degrees; the crates keep their measured sizes.", "Körperhöhe 1,82 m bis zur Kappe, 0,5 m über die Schulterstücke, die gemessenen Gelenke; die Karre misst 1,14 m entlang der Holme und 0,57 m über die 0,26-m-Räder und lehnt in 45 Grad; die Kisten behalten ihre gemessenen Größen."),
    simplified: T("Every part is a turned or prismatic solid on its bone; trunk and cap are plates pushed across in steps; tubes are square-edged bars in the leaning frame of the truck; crates are chamfered boxes.", "Jedes Teil ist ein Dreh- oder Prismenkörper auf seinem Knochen; Rumpf und Kappe sind gestuft quer geschobene Platten; Rohre sind kantige Stäbe im geneigten Rahmen der Karre; Kisten sind gefaste Quader."),
    omitted: T("Face, hair, jacket zip, single fingers, laces, bows of the handle, third brace, tape and labels, tyre tread.", "Gesicht, Haar, Jackenreißverschluss, einzelne Finger, Schnürsenkel, Bögen des Griffs, dritte Strebe, Klebeband und Etiketten, Reifenprofil."),
  },
  {
    essence: T("The same courier, truck and load as a body: octagonal limb shells with open joints, pockets, proud lights, stepped chest with band and chevron, stepped cap with peak, visor and comm nodes; rails with proud light lines, gussets, braces, handle, toe plate, axle, turned light rings with rotor bars and magenta hubs, three crates with proud straps, the top one clear of the stack.", "Derselbe Kurier mit Karre und Ladung als Körper: achteckige Gliederschalen mit offenen Gelenken, Taschen, vorstehende Lichter, gestufte Brust mit Band und Winkel, gestufte Kappe mit Schirm, Visier und Funkknoten; Holme mit vorstehenden Lichtlinien, Knotenbleche, Streben, Griff, Schaufel, Achse, gedrehte Lichtringe mit Rotorstegen und magentafarbenen Naben, drei Kisten mit vorstehenden Bändern, die oberste frei über dem Stapel."),
    proportions: T("Extents of the measured body at rest; wheels stand on the ground.", "Ausmaße des gemessenen Körpers in Ruhe; die Räder stehen auf dem Boden."),
    simplified: T("One rigid shell per bone; the truck and the crates ride on their own bones.", "Eine starre Schale je Knochen; Karre und Kisten sitzen auf ihren eigenen Knochen."),
    omitted: T("Seam lines without volume, face, single fingers, small hardware.", "Fugenlinien ohne Volumen, Gesicht, einzelne Finger, Kleinteile."),
  },
);
const hundred = a.sheet(100);
detailed(hundred, 100);
hundred.decide(
  {
    essence: T("Courier, truck and load in panels: limb shells with open knee and elbow, wedge hands, stepped chest with light band and chevron, peaked cap helmet with visor; rails with light line, gussets, handle, toe plate, axle, light rings with rotor and dark hub; three crates, one strap, the top crate hovering.", "Kurier, Karre und Ladung in Paneelen: Gliederschalen mit offenem Knie und Ellbogen, Keilhände, gestufte Brust mit Lichtband und Winkel, Kappenhelm mit Schirm und Visier; Holme mit Lichtlinie, Knotenbleche, Griff, Schaufel, Achse, Lichtringe mit Rotor und dunkler Nabe; drei Kisten, ein Band, die oberste Kiste schwebt."),
    proportions: T("Joints and extents of 1:50; lights widened to 10 to 45 mm, hover gap 40 mm.", "Gelenke und Ausmaße von 1:50; Lichter auf 10 bis 45 mm verbreitert, Schwebespalt 40 mm."),
    simplified: T("Pauldron and upper arm, palm and fingers are merged; shells have one taper; boots stand without soles.", "Schulterstück und Oberarm, Handfläche und Finger sind zusammengefasst; Schalen haben eine Verjüngung; Stiefel ohne Sohlen."),
    omitted: T("Pockets, shin lights, soles, comm nodes, seams, braces, second strap, magenta hubs, thumb.", "Taschen, Schienbeinlichter, Sohlen, Funkknoten, Fugen, Streben, zweites Band, magentafarbene Naben, Daumen."),
  },
  {
    essence: T("The 1:100 body: one shell per limb segment, stepped chest and cap, wedge hands; rails, light lines, gussets, handle, toe plate, axle, rings with rotor and hub, three crates and one strap.", "Der 1:100-Körper: eine Schale je Gliedsegment, gestufte Brust und Kappe, Keilhände; Holme, Lichtlinien, Knotenbleche, Griff, Schaufel, Achse, Ringe mit Rotor und Nabe, drei Kisten und ein Band."),
    proportions: T("Extents of the 1:50 body.", "Ausmaße des 1:50-Körpers."),
    simplified: T("Shells with one taper each.", "Schalen mit je einer Verjüngung."),
    omitted: T("Pockets, small lights, comm nodes, braces.", "Taschen, kleine Lichter, Funkknoten, Streben."),
  },
);
const twoHundred = a.sheet(200);
small(twoHundred);
twoHundred.decide(
  {
    essence: T("Courier, truck and load in modules: tapered limbs, boot wedges, block hands, pelvis, one trunk wedge with a cyan band and a magenta chest node, the raised cap with peak and cyan visor band; two rails, gussets, handle, toe plate, axle and two open cyan light rings; three crates in two teals, the top one hovering.", "Kurier, Karre und Ladung in Modulen: verjüngte Glieder, Stiefelkeile, Blockhände, Becken, ein Rumpfkeil mit cyanfarbenem Band und magentafarbenem Brustknoten, die erhabene Kappe mit Schirm und cyanfarbenem Visierband; zwei Holme, Knotenbleche, Griff, Schaufel, Achse und zwei offene cyanfarbene Lichtringe; drei Kisten in zwei Petroltönen, die oberste schwebt."),
    proportions: T("Measured joints and extents; rails 40 mm, band 50 mm, visor band 80 mm, ring width 50 mm, hover gap 60 mm so they print.", "Gemessene Gelenke und Ausmaße; Holme 40 mm, Band 50 mm, Visierband 80 mm, Ringbreite 50 mm, Schwebespalt 60 mm, damit sie drucken."),
    simplified: T("Abdomen, chest and neck are one wedge, boot and toe one wedge, two navy steps only, crates are plain boxes.", "Bauch, Brust und Hals sind ein Keil, Stiefel und Zehe ein Keil, nur zwei Marinestufen, Kisten sind schlichte Quader."),
    omitted: T("Open joints, pauldrons, gauntlet bands, rail lights, straps, rotors, hubs.", "Offene Gelenke, Schulterstücke, Stulpenbänder, Holmlichter, Bänder, Rotoren, Naben."),
  },
  {
    essence: T("The 1:200 body: tapered octagonal limbs, boot wedges, pelvis, trunk wedge with proud band and node, cap block with visor band; rails, gussets, handle, toe plate, axle, turned rings, three crates.", "Der 1:200-Körper: verjüngte achteckige Glieder, Stiefelkeile, Becken, Rumpfkeil mit vorstehendem Band und Knoten, Kappenblock mit Visierband; Holme, Knotenbleche, Griff, Schaufel, Achse, gedrehte Ringe, drei Kisten."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per module.", "Ein Körper je Modul."),
    omitted: T("Joints, fingers, small lights, hardware.", "Gelenke, Finger, kleine Lichter, Kleinteile."),
  },
);
const fiveHundred = a.sheet(500);
tiny(fiveHundred);
fiveHundred.decide(
  {
    essence: T("A 3.6 mm navy glyph behind a teal stack: a peaked cap block with a cyan visor band over a trunk wedge, two plates per limb, boot wedges; the truck as two dark rails, handle and toe plate on two cyan annuli, the crates as one stepped teal plate.", "Eine 3,6 mm große marineblaue Glyphe hinter einem petrolfarbenen Stapel: ein Kappenblock mit Schirm und cyanfarbenem Visierband über einem Rumpfkeil, zwei Platten je Glied, Stiefelkeile; die Karre als zwei dunkle Holme, Griff und Schaufel auf zwei cyanfarbenen Kreisringen, die Kisten als eine gestufte petrolfarbene Platte."),
    proportions: T("Measured stature and extents; rails 40 mm, toe plate 60 mm, ring width 80 mm so they print.", "Gemessene Körperhöhe und Ausmaße; Holme 40 mm, Schaufel 60 mm, Ringbreite 80 mm, damit sie drucken."),
    simplified: T("Pelvis and trunk are one wedge, forearm and hand one plate, the three crates one stepped plate that sits on the stack without a gap.", "Becken und Rumpf sind ein Keil, Unterarm und Hand eine Platte, die drei Kisten eine gestufte Platte ohne Spalt."),
    omitted: T("Magenta, chest band, gussets, axle, joints, hands, hover gap.", "Magenta, Brustband, Knotenbleche, Achse, Gelenke, Hände, Schwebespalt."),
  },
  {
    essence: T("The 1:500 body: cap block with visor band, trunk wedge, tapered limbs, boot wedges, rails, handle, toe plate, two turned rings, one stepped crate block.", "Der 1:500-Körper: Kappenblock mit Visierband, Rumpfkeil, verjüngte Glieder, Stiefelkeile, Holme, Griff, Schaufel, zwei gedrehte Ringe, ein gestufter Kistenblock."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per plate of the drawing.", "Ein Körper je Platte der Zeichnung."),
    omitted: T("Everything below 0.04 m.", "Alles unter 0,04 m."),
  },
);
const helmetSections = {
  50: [-0.004,0.81,[-0.064,0.062],[-0.028,0.101],[0.072,0.107],[0.129,0.086],[0.181,0.048]],
  100: [-0.004,0.81,[-0.064,0.059],[-0.018,0.105],[0.079,0.107],[0.14,0.076],[0.181,0.047]],
  200: [-0.004,0.82,[-0.064,0.055],[-0.008,0.106],[0.104,0.105],[0.181,0.045]],
  500: [-0.004,0.82,[-0.064,0.047],[0.002,0.106],[0.106,0.104],[0.181,0.043]],
} as const;
const chestSections = {
  50: [-0.004,1.42,[0.175,0.105],[0.24,0.14],[0.389,0.14],[0.454,0.11],[0.485,0.073]],
  100: [-0.004,1.42,[0.175,0.099],[0.253,0.14],[0.396,0.14],[0.46,0.102],[0.485,0.072]],
  200: [-0.004,1.42,[0.02,0.093],[0.123,0.129],[0.386,0.14],[0.445,0.119],[0.49,0.068]],
  500: [-0.004,1.43,[-0.195,0.089],[-0.074,0.125],[0.37,0.14],[0.49,0.063]],
} as const;
for(const sheet of a.sheets){
  panel(sheet, "cap", helmetSections[sheet.scale]);
  sheet.slab("head","brim-crest","hull-lift",[4.1,6.1,6.1],[[.042,1.71],[.169,1.709],[.189,1.721],[.185,1.736],[.088,1.755],[.042,1.746]],-.074,.074,{material:"wool-cap"});
  panel(sheet, sheet.scale <= 100 ? "chest" : "trunk", chestSections[sheet.scale]);
}
a.write(T("Drawn and modelled by hand for the futuristic style on the rig of the asset at four scales; the courier is turned and prismatic solids on his bones, the hand truck and the crates are written in the leaning frames of their bones, the wheels are light rings on the axle bone.", "Von Hand für den futuristischen Stil auf dem Rig des Assets in vier Maßstäben gezeichnet und modelliert; der Kurier besteht aus Dreh- und Prismenkörpern auf seinen Knochen, Sackkarre und Kisten sind in den geneigten Rahmen ihrer Knochen geschrieben, die Räder sind Lichtringe auf dem Achsknochen."));
