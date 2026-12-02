/** 🛵️ The mobility scooter user, handcrafted futuristic at 1:50, 1:100, 1:200 and 1:500 (worker a): a four-wheeled pod of chamfered plates (deck with a cyan edge light, rear shroud with a magenta tail light, nose with a white head light, a tiller of shaft plates on a dark core with a cyan light line, a hologram console and a hologram basket, a seat slab on a magenta edge light, a back shield with a lit slot, armrests that are hovering cyan light bars, wheels as cyan light rings) and its seated rider in plated fleece with a visor helmet. `sh ./🧰️run.sh ./mobility-scooter-user.ts` writes the rendition.
 * The scooter hangs on chassis and wheel bones, the rider on the body bones; limbs are turned solids, plates are pushed across (bench of worker b). Heights are floor heights.
 * @see ../🎚️futuristic-scale-rules.md
 */
import { Atelier, box, octagon } from "./🧰️bench-b.ts";
import type { P, Sheet, Text, V } from "./🧰️bench-b.ts";

const a = new Atelier("👤️humans/mobility-scooter-user", { "hull-deep": "battery-case", hull: "abs-shell", "hull-lift": "abs-shell", holo: "steel-wire", visor: "steel-wire", cyan: "lamp-lens", magenta: "lamp-lens", glow: "lamp-lens" });
const T = (en: string, de: string): Text => ({ en, de });
const fleece = { material: "fleece" }, leg = { material: "denim" }, shoe = { material: "canvas-sneaker" }, hat = { material: "knit-wool" }, glove = { material: "leather-glove" }, skin = { material: "skin" }, vinyl = { material: "vinyl" }, tube = { material: "steel-tube" }, grip = { material: "rubber-grip" };
const SIDES = [["l", 1], ["r", -1]] as const;
const z3 = (e: number, f: number, p: number) => [e, f, p] as const;
const HELMET: V[] = [[-0.13, 1.26], [0.02, 1.26], [0.067, 1.305], [0.067, 1.39], [0.043, 1.43], [-0.005, 1.477], [-0.135, 1.477], [-0.181, 1.432], [-0.181, 1.31]];
const CHEEK: V[] = [[-0.115, 1.3], [0.03, 1.3], [0.067, 1.33], [0.067, 1.39], [0.03, 1.428], [-0.145, 1.428], [-0.172, 1.39], [-0.172, 1.33]];
const VISOR: V[] = [[-0.03, 1.35], [0.072, 1.334], [0.072, 1.388], [0.05, 1.417], [-0.015, 1.417]];
const CHEST: V[] = [[-0.09, 0.72], [0.165, 0.74], [0.169, 0.9], [0.13, 1.1], [0.06, 1.235], [-0.11, 1.251], [-0.186, 1.2], [-0.186, 1.05], [-0.13, 0.8]];
const PELVIS: V[] = [[-0.078, 0.56], [0.152, 0.56], [0.152, 0.72], [0.12, 0.769], [-0.05, 0.769], [-0.078, 0.72]];
const NECK: V[] = [[-0.148, 1.19], [-0.02, 1.19], [-0.01, 1.3], [-0.14, 1.32]];
const SEAT: V[] = [[-0.15, 0.5], [-0.13, 0.46], [0.33, 0.46], [0.37, 0.5], [0.37, 0.557], [-0.15, 0.557]];
const BACK: V[] = [[-0.25, 0.56], [-0.2, 0.51], [-0.08, 0.51], [-0.055, 0.56], [-0.075, 1.03], [-0.12, 1.074], [-0.2, 1.074], [-0.25, 1.03]];
const SHROUD: V[] = [[-0.21, 0.3], [-0.18, 0.27], [0.29, 0.27], [0.29, 0.33], [0.26, 0.36], [-0.18, 0.36], [-0.21, 0.33]];
const NOSE: V[] = [[0.8, 0.13], [0.83, 0.1], [1.05, 0.1], [1.08, 0.13], [1.08, 0.3], [1, 0.38], [0.8, 0.38]];
const COVER: V[] = [[0.805, 0.255], [0.945, 0.255], [0.945, 0.42], [0.9, 0.515], [0.83, 0.515], [0.805, 0.45]];
const TILLER: V[] = [[0.859, 0.31], [0.928, 0.343], [0.672, 0.87], [0.6, 0.84]];
const CONSOLE: V[] = [[0.582, 0.86], [0.69, 0.847], [0.708, 0.9], [0.65, 0.953], [0.6, 0.953]];
const SHOE: V[] = [[0.471, 0.172], [0.69, 0.158], [0.69, 0.19], [0.62, 0.245], [0.5, 0.255], [0.471, 0.225]];
const TOE: V[] = [[0.672, 0.154], [0.74, 0.154], [0.76, 0.17], [0.76, 0.19], [0.672, 0.211]];
const GRIP: V[] = [[-0.005, -0.034], [-0.005, 0.034], [0.06, 0.04], [0.12, 0.036], [0.165, 0.015], [0.165, -0.02], [0.12, -0.034]];
const WHEELS = [["rear-wheel", 0], ["front-wheel", 0.92]] as const;

/** ⭕️ The four wheels as light rings: `level` 0 ring, rotor and magenta hub, 1 ring and rotor, 2 open ring, 3 light disc. */
function wheelProjection(s: Sheet, bone: string, id: string, swatch: string, radius: number, inner: number, outer: number, zFront: number, zPlan: number, role: "body" | "detail" = "body"): void {
  const rim: V[] = Array.from({ length: 32 }, (_, i) => [radius * Math.cos(i * Math.PI / 16), radius * Math.sin(i * Math.PI / 16)]);
  const solid = { kind: "extruded", sweep: "w", z0: Math.min(inner, outer), z1: Math.max(inner, outer) };
  for (const [view, z] of [["front", zFront], ["plan", zPlan]] as const) {
    s.on(view).plate(bone, id, swatch, z, rim);
    Object.assign(s.geometry[view].at(-1)!, { points: rim, solid, role });
  }
}

function wheels(s: Sheet, level: 0 | 1 | 2 | 3): void {
  const inner = level === 2 ? 0.075 : 0.09;
  for (const [bone, x] of WHEELS) {
    for (const [side, w] of SIDES) {
      const far = side === "l";
      const hub: P = [x, 0.125, 0], axis: P = [0, 0, w];
      const ze = far ? 0.5 : 9, zf = x > 0 ? 8 : 0.4;
      if (level === 3) {
        s.turned(bone, `${bone}-${side}`, "cyan", hub, axis, [[0.195, 0], [0.195, 0.125], [0.275, 0.125], [0.275, 0]], { role: "body", material: "pu-tyre" });
        s.on("elevation").disc(bone, `${bone}-${side}`, "cyan", ze, [x, 0.125], 0.125, "body");
      } else {
        s.turned(bone, `${bone}-${side}`, "cyan", hub, axis, [[0.195, inner], [0.195, 0.125], [0.275, 0.125], [0.275, inner], [0.195, inner]], { role: "body", material: "pu-tyre" });
        s.on("elevation").ring(bone, `${bone}-${side}`, "cyan", ze, [x, 0.125], 0.125, inner);
      }
      wheelProjection(s, bone, `${bone}-${side}`, "cyan", 0.125, w * 0.195, w * 0.275, zf, 0.3);
      if (level <= 1) {
        s.turned(bone, `${bone}-rotor-${side}`, "hull-deep", hub, axis, [[0.21, 0.035], [0.21, 0.07], [0.281, 0.07], [0.281, 0.035], [0.21, 0.035]], { material: "aluminium-rim" });
        s.on("elevation").ring(bone, `${bone}-rotor-${side}`, "hull-deep", ze + 0.1, [x, 0.125], 0.07, 0.035);
        wheelProjection(s, bone, `${bone}-rotor-${side}`, "hull-deep", 0.07, w * 0.21, w * 0.281, zf + 0.05, 0.35);
      }
      if (level === 0) {
        s.turned(bone, `${bone}-hub-${side}`, "magenta", hub, axis, [[0.2, 0], [0.2, 0.03], [0.284, 0.03], [0.284, 0]], { material: "aluminium-rim" });
        s.on("elevation").disc(bone, `${bone}-hub-${side}`, "magenta", ze + 0.2, [x, 0.125], 0.03);
        wheelProjection(s, bone, `${bone}-hub-${side}`, "magenta", 0.03, w * 0.2, w * 0.284, zf + 0.1, 0.4, "detail");
      }
    }
  }
}

/** ✨️ The chest light, cut in the front view and standing proud of the leaning chest. */
function chestLight(s: Sheet, outline: readonly V[], x0: number, x1: number, y0: number, y1: number, half: number): void {
  s.fore("torso", "chest-light", "magenta", outline, x0, x1, fleece);
  s.on("elevation").strip("torso", "chest-light", "magenta", 5.7, box(x0, y0, x1, y1));
  s.on("front").strip("torso", "chest-light", "magenta", 3.7, outline);
  s.on("plan").strip("torso", "chest-light", "magenta", 4.4, box(x0, -half, x1, half));
}
/** 🔷️ The companion shard hovering over the left shoulder. */
function shard(s: Sheet, r: number, tiers: boolean): void {
  const at: V = [-0.12, 0.225], y = 1.37;
  if (tiers) s.top("torso", "companion-keel", "holo", octagon(...at, r), y - r, y, { role: "body", taper: [0.3, 1] }).top("torso", "companion-crown", "holo", octagon(...at, r), y, y + r, { role: "body", taper: [1, 0.3] });
  else s.top("torso", "companion", "holo", octagon(...at, r), y - r, y + r, { role: "body" });
  s.on("elevation").pane("torso", "companion", "holo", 7, octagon(at[0], y, r), null);
  s.on("front").pane("torso", "companion", "holo", 7, octagon(at[1], y, r), null);
  s.on("plan").pane("torso", "companion", "holo", 7, octagon(...at, r), null);
}

/** 🛵️ The scooter at plate level (`fine`) and panel level. */
function scooter(s: Sheet, fine: boolean): void {
  const c = "chassis";
  s.slab(c, "battery", "hull-deep", z3(1, 0.6, 0.6), box(-0.12, 0.1, 0.26, 0.27, 0.03), -0.17, 0.17)
    .slab(c, "deck", "hull", z3(1.1, 0.9, 0.5), box(0.2, 0.105, 0.86, 0.155, 0.015), -0.16, 0.16)
    .slab(c, "deck-light", "cyan", z3(1.2, 0.95, 0.45), box(0.24, fine ? 0.12 : 0.115, 0.82, fine ? 0.14 : 0.145), -0.166, 0.166)
    .slab(c, "rear-shroud", "hull-lift", z3(2, 0.7, 0.8), SHROUD, -0.3, 0.3)
    .slab(c, "tail-light", "magenta", z3(2.1, 0.75, 0.85), box(-0.218, 0.302, -0.2, fine ? 0.332 : 0.338), -0.2, 0.2)
    .slab(c, "front-nose", "hull-lift", z3(2, 8.5, 0.9), NOSE, -0.17, 0.17)
    .slab(c, "front-fender", "hull", z3(2.1, 8.4, 1), box(0.77, 0.3, 1.07, 0.36, 0.02), -0.285, 0.285)
    .slab(c, "bumper", "hull-deep", z3(1.9, 8.6, 0.55), box(1.045, 0.135, 1.095, 0.185, 0.015), -0.215, 0.215)
    .slab(c, "headlight", "glow", z3(2.3, 9, 1.1), box(1.07, 0.3, 1.095, 0.36), -0.045, 0.045)
    .slab(c, "seat", "hull-lift", z3(2.5, 1.5, 1.6), SEAT, -0.24, 0.24, vinyl)
    .slab(c, "seat-light", "magenta", z3(2.6, 1.55, 1.55), box(-0.12, fine ? 0.475 : 0.47, 0.34, fine ? 0.495 : 0.5), -0.246, 0.246, vinyl)
    .slab(c, "backrest", "hull", z3(2.6, 1.2, 2.4), BACK, -0.23, 0.23, vinyl)
    .slab(c, "back-slot", "cyan", z3(2.7, 1.1, 2.35), box(-0.258, 0.79, -0.245, fine ? 0.83 : 0.84), -0.14, 0.14, vinyl)
    .slab(c, "armrest-l", "cyan", z3(0.8, 4.6, 3), box(-0.08, 0.65, 0.28, 0.685), 0.24, 0.298, vinyl)
    .slab(c, "armrest-r", "cyan", z3(8, 4.6, 3), box(-0.08, 0.65, 0.28, 0.685), -0.298, -0.24, vinyl)
    .slab(c, "tiller-cover", "hull", z3(3.2, 7.2, 3.1), COVER, -0.045, 0.045)
    .slab(c, "basket", "holo", z3(3, 7.6, 2.2), box(0.72, 0.49, 0.96, 0.75, 0.04), -0.18, 0.18, { role: "glazing" })
    .slab(c, "handlebar", "hull-deep", z3(3.4, 7.8, 3.6), box(0.586, 0.851, 0.614, 0.879), -0.249, 0.249, tube)
    .slab(c, "grip-l", "cyan", z3(0.9, 7.85, 3.65), box(0.581, 0.846, 0.619, 0.884), 0.141, 0.254, grip)
    .slab(c, "grip-r", "cyan", z3(8.1, 7.85, 3.65), box(0.581, 0.846, 0.619, 0.884), -0.254, -0.141, grip)
    .slab(c, "console", "holo", z3(3.5, 7.9, 3.7), CONSOLE, -0.12, 0.12, { role: "glazing", material: "abs-shell" });
  if (fine)
    s.slab(c, "rear-axle", "hull-deep", z3(0.9, 0.5, 0.4), box(-0.03, 0.105, 0.03, 0.145), -0.27, 0.27, { material: "motor-alloy" })
      .slab(c, "front-axle", "hull-deep", z3(0.9, 7.9, 0.4), box(0.9, 0.105, 0.94, 0.145), -0.225, 0.225, tube)
      .slab(c, "heel-rest", "hull", z3(1.3, 1, 0.7), box(0.385, 0.15, 0.475, 0.22, [0, 0, 0.02, 0]), -0.15, 0.15)
      .slab(c, "seat-post", "hull-deep", z3(1.4, 1.4, 1.5), box(0.07, 0.3, 0.13, 0.5), -0.03, 0.03, tube)
      .slab(c, "tiller-core", "hull-deep", z3(3, 7, 3.15), [[0.875, 0.3], [0.915, 0.3], [0.635, 0.88], [0.6, 0.865]], -0.02, 0.02, tube)
      .slab(c, "tiller-0", "hull-lift", z3(3.1, 7.1, 3.2), [[0.837, 0.339], [0.9, 0.369], [0.804, 0.567], [0.741, 0.536]], -0.035, 0.035)
      .slab(c, "tiller-1", "hull-lift", z3(3.1, 7.1, 3.2), [[0.728, 0.563], [0.791, 0.594], [0.686, 0.81], [0.623, 0.779]], -0.035, 0.035)
      .slab(c, "tiller-light", "cyan", z3(3.3, 7.15, 3.25), [[0.842, 0.386], [0.86, 0.394], [0.685, 0.754], [0.667, 0.745]], -0.038, 0.038)
      .slab(c, "basket-rim", "cyan", z3(3.05, 7.65, 2.25), box(0.714, 0.735, 0.966, 0.755), -0.186, 0.186);
  else
    s.slab(c, "tiller", "hull-lift", z3(3.1, 7.1, 3.2), TILLER, -0.035, 0.035)
      .slab(c, "tiller-light", "cyan", z3(3.3, 7.15, 3.25), [[0.838, 0.384], [0.864, 0.396], [0.689, 0.756], [0.663, 0.743]], -0.04, 0.04);
}

/** 🧍️ The rider at plate level (`fine`) and panel level. */
function rider(s: Sheet, fine: boolean): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 3.6 : 5, za = far ? 3.8 : 6;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", z3(zl, 2, 2), fine ? [[0.02, 0.085], [0.06, 0.09], [0.36, 0.07], [0.39, 0.058]] : [[0.02, 0.09], [0.39, 0.064]], { far, ...leg })
      .lathe(`shank-${side}`, `knee-joint-${side}`, "hull-deep", z3(zl - 0.2, 6.3, 1.9), [[-0.03, 0.052], [0.035, 0.052]], { far, ...leg })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(zl + 0.1, 6.4, 1.8), fine ? [[0.035, 0.062], [0.12, 0.068], [0.33, 0.05], [0.37, 0.042]] : [[0.035, 0.066], [0.12, 0.068], [0.37, 0.044]], { far, ...leg })
      .prism(`shank-${side}`, `shin-light-${side}`, "cyan", z3(zl + 0.3, 6.5, 1.85), fine ? [[0.12, 0.062], [0.12, 0.078], [0.3, 0.058], [0.3, 0.044]] : [[0.12, 0.058], [0.12, 0.08], [0.3, 0.06], [0.3, 0.04]], fine ? -0.012 : -0.015, fine ? 0.012 : 0.015, leg)
      .slab(`foot-${side}`, `shoe-${side}`, "hull-deep", z3(zl + 0.4, 6.6, 1.2), fine ? SHOE : [[0.471, 0.158], [0.69, 0.154], [0.69, 0.19], [0.62, 0.245], [0.5, 0.255], [0.471, 0.225]], w * 0.033, w * 0.139, shoe)
      .slab(`toe-${side}`, `toe-${side}`, "hull-deep", z3(zl + 0.45, 6.7, 1.25), TOE, w * 0.033, w * 0.139, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", z3(za, 4, 4.8), fine ? [[0.066, 0.052], [0.29, 0.046], [0.31, 0.032]] : [[0.066, 0.052], [0.31, 0.044]], { far, ...fleece })
      .lathe(`arm-${side}`, `pauldron-${side}`, "hull-lift", z3(za + 0.3, 4.3, 5), fine ? [[-0.034, 0.04], [-0.01, 0.064], [0.05, 0.064], [0.08, 0.04]] : [[-0.034, 0.064], [0.08, 0.064]], { far, ...fleece })
      .lathe(`forearm-${side}`, `glove-${side}`, "hull-lift", z3(za + 0.1, 4.1, 4.7), fine ? [[0.016, 0.042], [0.08, 0.048], [0.2, 0.042], [0.235, 0.032]] : [[-0.03, 0.04], [0.08, 0.048], [0.235, 0.036]], { far, ...glove })
      .lathe(`forearm-${side}`, `glove-light-${side}`, "cyan", z3(za + 0.2, 4.2, 4.75), fine ? [[0.1, 0.0495], [0.126, 0.0485]] : [[0.1, 0.05], [0.13, 0.0485]], glove)
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", z3(za + 0.05, 4.05, 4.6), GRIP, -0.02, 0.02, { far, ...glove });
    if (fine)
      s.slab(`foot-${side}`, `sole-${side}`, "magenta", z3(zl + 0.5, 6.65, 1.15), [[0.471, 0.158], [0.688, 0.154], [0.688, 0.168], [0.471, 0.174]], w * 0.03, w * 0.142, shoe)
        .lathe(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", z3(za - 0.2, 3.8, 4.5), [[-0.03, 0.036], [0.03, 0.036]], { far, ...fleece });
  }
  s.slab("pelvis", "pelvis", "hull-deep", z3(4.3, 3, 3.5), PELVIS, -0.19, 0.19, leg)
    .slab("neck", "neck", "hull-deep", z3(4.4, 3.3, 4.6), NECK, -0.058, 0.058, hat)
    .slab("torso", "chest", "hull-lift", z3(5.5, 3.5, 4), CHEST, -0.19, 0.19, fleece)
    .slab("head", "helmet", "hull-lift", z3(6.2, 6, 6), HELMET, -0.052, 0.052, hat)
    .slab("head", "helmet-cheeks", "hull-lift", z3(6.25, 6.05, 5.9), CHEEK, -0.087, 0.087, hat)
    .slab("head", "visor", "cyan", z3(6.4, 6.2, 6.2), VISOR, -0.091, 0.091, skin);
  chestLight(s, [[-0.062, 1.05], [0, 1.004], [0.062, 1.05], [0.062, 1.08], [0, 1.034], [-0.062, 1.08]], 0.128, fine ? 0.158 : 0.162, 1.004, 1.08, 0.062);
  shard(s, 0.032, fine);
}

/** 🛵️ 1:200 (module level). */
function small(s: Sheet): void {
  const c = "chassis";
  s.slab(c, "battery", "hull-deep", z3(1, 0.6, 0.6), box(-0.12, 0.1, 0.26, 0.27), -0.17, 0.17)
    .slab(c, "deck", "hull", z3(1.1, 0.9, 0.5), box(0.2, 0.105, 0.86, 0.155), -0.16, 0.16)
    .slab(c, "rear-shroud", "hull", z3(2, 0.7, 0.8), SHROUD, -0.3, 0.3)
    .slab(c, "front-nose", "hull", z3(2, 8.5, 0.9), [[0.77, 0.1], [1.05, 0.1], [1.09, 0.14], [1.09, 0.3], [1.01, 0.38], [0.77, 0.38]], -0.285, 0.285)
    .slab(c, "headlight", "glow", z3(2.3, 9, 1.1), box(1.055, 0.29, 1.1, 0.345), -0.1, 0.1)
    .slab(c, "seat", "hull-deep", z3(2.5, 1.5, 1.6), SEAT, -0.24, 0.24, vinyl)
    .slab(c, "seat-light", "magenta", z3(2.6, 1.55, 1.55), box(-0.13, 0.465, 0.35, 0.5), -0.248, 0.248, vinyl)
    .slab(c, "backrest", "hull-deep", z3(2.6, 1.2, 2.4), BACK, -0.23, 0.23, vinyl)
    .slab(c, "armrest-l", "cyan", z3(0.8, 4.6, 3), box(-0.08, 0.645, 0.28, 0.69), 0.24, 0.298, vinyl)
    .slab(c, "armrest-r", "cyan", z3(8, 4.6, 3), box(-0.08, 0.645, 0.28, 0.69), -0.298, -0.24, vinyl)
    .slab(c, "tiller", "hull", z3(3.1, 7.1, 3.2), [[0.845, 0.26], [0.945, 0.3], [0.672, 0.87], [0.6, 0.84]], -0.04, 0.04)
    .slab(c, "basket", "holo", z3(3, 7.6, 2.2), box(0.72, 0.49, 0.96, 0.75, 0.04), -0.18, 0.18, { role: "glazing" })
    .slab(c, "handlebar", "hull-deep", z3(3.4, 7.8, 3.6), box(0.575, 0.84, 0.625, 0.89), -0.25, 0.25, tube);
  wheels(s, 2);
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 3.6 : 5, za = far ? 3.8 : 6;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", z3(zl, 2, 2), [[0.02, 0.09], [0.42, 0.064]], { far, ...leg })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(zl + 0.1, 6.4, 1.8), [[0, 0.066], [0.39, 0.044]], { far, ...leg })
      .slab(`foot-${side}`, `shoe-${side}`, "hull-deep", z3(zl + 0.4, 6.6, 1.2), [[0.471, 0.158], [0.76, 0.154], [0.76, 0.19], [0.62, 0.245], [0.471, 0.255]], w * 0.033, w * 0.139, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", z3(za + 0.3, 4.3, 5), [[-0.03, 0.044], [-0.008, 0.064], [0.05, 0.064], [0.08, 0.05], [0.318, 0.044]], { far, ...fleece })
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", z3(za + 0.1, 4.1, 4.7), [[0, 0.046], [0.25, 0.038]], { far, ...glove })
      .lathe(`forearm-${side}`, `glove-light-${side}`, "cyan", z3(za + 0.2, 4.2, 4.75), [[0.1, 0.0455], [0.14, 0.044]], glove)
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", z3(za, 4, 4.6), [[0, -0.034], [0, 0.034], [0.165, 0.022], [0.165, -0.03]], -0.02, 0.02, { far, ...glove });
  }
  s.slab("pelvis", "pelvis", "hull-deep", z3(4.3, 3, 3.5), PELVIS, -0.19, 0.19, leg)
    .slab("neck", "neck", "hull-deep", z3(4.4, 3.3, 4.6), NECK, -0.058, 0.058, hat)
    .slab("torso", "trunk", "hull", z3(5.5, 3.5, 4), CHEST, -0.19, 0.19, fleece)
    .slab("head", "helmet", "hull-lift", z3(6.2, 6, 6), [[-0.13, 1.26], [0.02, 1.26], [0.067, 1.305], [0.067, 1.39], [-0.005, 1.477], [-0.135, 1.477], [-0.181, 1.432], [-0.181, 1.31]], -0.087, 0.087, hat)
    .slab("head", "visor", "cyan", z3(6.4, 6.2, 6.2), box(-0.03, 1.34, 0.072, 1.405), -0.092, 0.092, skin);
  chestLight(s, octagon(0, 1.04, 0.03), 0.128, 0.166, 1.01, 1.07, 0.03);
  shard(s, 0.035, false);
}

/** 🛵️ 1:500 (glyph level). */
function tiny(s: Sheet): void {
  const c = "chassis";
  s.slab(c, "pod", "hull", z3(1, 8.5, 0.6), [[-0.21, 0.1], [1.05, 0.1], [1.095, 0.145], [1.095, 0.3], [1.015, 0.38], [0.77, 0.38], [0.77, 0.16], [0.29, 0.16], [0.29, 0.36], [-0.21, 0.36]], -0.29, 0.29)
    .slab(c, "seat", "hull-deep", z3(2.5, 1.5, 1.6), [[-0.25, 0.46], [0.37, 0.46], [0.37, 0.557], [-0.055, 0.557], [-0.075, 1.074], [-0.25, 1.074]], -0.23, 0.23, vinyl)
    .slab(c, "tiller", "hull", z3(3.1, 7.1, 3.2), [[0.83, 0.3], [0.945, 0.3], [0.68, 0.9], [0.575, 0.9]], -0.0625, 0.0625)
    .slab(c, "handlebar", "hull-deep", z3(3.4, 7.8, 3.6), box(0.57, 0.835, 0.67, 0.915), -0.24, 0.24, tube)
    .slab(c, "basket", "visor", z3(3, 7.6, 2.2), box(0.72, 0.49, 0.96, 0.75), -0.18, 0.18, { role: "body" });
  wheels(s, 3);
  for (const [side, w] of SIDES) {
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", z3(5, 2, 2), [[0.02, 0.09], [0.42, 0.068]], leg)
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(5.1, 6.4, 1.8), [[0, 0.068], [0.39, 0.0625]], leg)
      .slab(`foot-${side}`, `shoe-${side}`, "hull-deep", z3(5.4, 6.6, 1.2), [[0.471, 0.156], [0.76, 0.156], [0.76, 0.2], [0.62, 0.255], [0.471, 0.255]], w * 0.03, w * 0.145, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", z3(6.1, 4.1, 5), [[-0.03, 0.064], [0.318, 0.056]], fleece)
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", z3(6, 4, 4.7), [[0, 0.054], [0.41, 0.046]], glove);
  }
  s.slab("torso", "trunk", "hull", z3(5.5, 3.5, 4), [[-0.078, 0.56], [0.152, 0.56], [0.169, 0.9], [0.13, 1.1], [0.06, 1.235], [-0.11, 1.251], [-0.186, 1.2], [-0.186, 1.05]], -0.19, 0.19, fleece)
    .slab("head", "helmet", "hull-deep", z3(6.2, 6, 6), [[-0.125, 1.215], [0.012, 1.215], [0.067, 1.27], [0.067, 1.42], [0.01, 1.477], [-0.125, 1.477], [-0.181, 1.42], [-0.181, 1.27]], -0.087, 0.087, hat)
    .slab("head", "visor", "cyan", z3(6.4, 6.2, 6.2), box(-0.045, 1.325, 0.073, 1.4), -0.092, 0.092, { ...skin, role: "body" });
}

const fifty = a.sheet(50);
scooter(fifty, true);
wheels(fifty, 0);
rider(fifty, true);
fifty.decide(
  {
    essence: T("A four-wheeled pod of plates and its seated rider: a deck with a cyan edge light between a dark battery block under a raised rear shroud with a magenta tail light and a faceted nose with fender, bumper and a white head light; a tiller of two shaft plates on a dark core with a cyan light line, rising from a cover to a hologram console and a handlebar with cyan light grips; a scan-lined hologram basket with a cyan rim; a seat slab on a magenta edge light, a back shield with a lit slot, and armrests that are cyan light bars hovering without posts; wheels as cyan light rings round a floating rotor with a magenta hub. The rider wears plated fleece: chest shell with the magenta chevron, shoulder plates, gloves with a cyan band gripping, trouser shells with open knees and shin lights, shoes on magenta soles on the heel rest, a visor helmet, the companion shard over the shoulder.", "Eine vierrädrige Kapsel aus Platten und ihr sitzender Fahrer: ein Deck mit cyanfarbenem Kantenlicht zwischen einem dunklen Akkublock unter einer erhabenen Heckhaube mit magentafarbenem Rücklicht und einem facettierten Bug mit Kotflügel, Stoßfänger und weißem Scheinwerfer; eine Lenksäule aus zwei Schaftplatten auf dunklem Kern mit cyanfarbener Lichtlinie, die aus einer Abdeckung zu einer Hologrammkonsole und einem Lenker mit cyanfarbenen Lichtgriffen steigt; ein Hologrammkorb mit Scanlinien und cyanfarbenem Rand; eine Sitzplatte auf magentafarbenem Kantenlicht, ein Rückenschild mit Lichtschlitz und Armlehnen, die als cyanfarbene Lichtbalken ohne Stützen schweben; Räder als cyanfarbene Lichtringe um einen schwebenden Rotor mit magentafarbener Nabe. Der Fahrer trägt Plattenfleece: Brustschale mit magentafarbenem Winkel, Schulterplatten, greifende Handschuhe mit cyanfarbenem Band, Hosenschalen mit offenen Knien und Schienbeinlichtern, Schuhe auf magentafarbenen Sohlen auf der Fersenstütze, ein Visierhelm, die Begleitscherbe über der Schulter."),
    proportions: T("1.345 m long, 0.60 m wide, 1.48 m to the helmet top; wheels 0.25 m; seat at 0.557 m: the measured scooter and rider.", "1,345 m lang, 0,60 m breit, 1,48 m bis zur Helmoberkante; Räder 0,25 m; Sitz auf 0,557 m: der gemessene Scooter mit Fahrer."),
    simplified: T("Every scooter part is a plate cut in the side view and pushed across; the rider's limbs are turned shells (circles in plan); the armrest posts are gone so the bars hover.", "Jedes Scooterteil ist eine in der Seitenansicht geschnittene und quer geschobene Platte; die Glieder des Fahrers sind gedrehte Schalen (im Grundriss Kreise); die Armlehnenstützen fehlen, damit die Balken schweben."),
    omitted: T("Motor, cables, brake lever, wire mesh of the basket, face, hair, fingers.", "Motor, Kabel, Bremshebel, Drahtgeflecht des Korbs, Gesicht, Haare, Finger."),
  },
  {
    essence: T("The pod and rider as rigid solids: battery block, deck with proud light band, axles, heel rest, shroud with tail light, nose, fender, bumper, head-light block, seat post, seat slab on a light band, back shield with slot, hovering armrest bars, tiller core with two shaft plates and a light fin, cover, console and basket panes with rim, handlebar with light grips, four light rings with rotor and hub on the wheel bones; the rider of octagonal limb shells, pelvis, leaning chest shell with proud chevron, two-tier helmet with visor band, shard of keel and crown.", "Kapsel und Fahrer als starre Körper: Akkublock, Deck mit vorstehendem Lichtband, Achsen, Fersenstütze, Haube mit Rücklicht, Bug, Kotflügel, Stoßfänger, Scheinwerferblock, Sitzstütze, Sitzplatte auf einem Lichtband, Rückenschild mit Schlitz, schwebende Armlehnenbalken, Lenksäulenkern mit zwei Schaftplatten und Lichtfinne, Abdeckung, Konsolen- und Korbscheiben mit Rand, Lenker mit Lichtgriffen, vier Lichtringe mit Rotor und Nabe auf den Radknochen; der Fahrer aus achteckigen Gliedschalen, Becken, geneigter Brustschale mit vorstehendem Winkel, zweistufigem Helm mit Visierband, Scherbe aus Kiel und Krone."),
    proportions: T("Extents of the measured scooter and body at rest.", "Ausmaße des gemessenen Scooters und Körpers in Ruhe."),
    simplified: T("Plates are chamfered in the side view only; the basket is a solid hologram block.", "Platten sind nur in der Seitenansicht gefast; der Korb ist ein massiver Hologrammblock."),
    omitted: T("Motor, cables, mesh, fingers.", "Motor, Kabel, Geflecht, Finger."),
  },
);
const hundred = a.sheet(100);
scooter(hundred, false);
wheels(hundred, 1);
rider(hundred, false);
hundred.decide(
  {
    essence: T("The pod at panel level: battery, deck with edge light, shroud with tail light, nose with fender, bumper and head light, one tiller plate with its light line on a cover, console, handlebar with light grips, hologram basket, seat on its magenta light, back shield with slot, hovering armrest bars, light rings with rotor; the rider with one shell per limb segment, shin lights, gloves with band, chest shell with chevron, visor helmet, shard.", "Die Kapsel auf Paneelebene: Akku, Deck mit Kantenlicht, Haube mit Rücklicht, Bug mit Kotflügel, Stoßfänger und Scheinwerfer, eine Lenksäulenplatte mit ihrer Lichtlinie auf einer Abdeckung, Konsole, Lenker mit Lichtgriffen, Hologrammkorb, Sitz auf seinem magentafarbenen Licht, Rückenschild mit Schlitz, schwebende Armlehnenbalken, Lichtringe mit Rotor; der Fahrer mit einer Schale je Gliedabschnitt, Schienbeinlichtern, Handschuhen mit Band, Brustschale mit Winkel, Visierhelm, Scherbe."),
    proportions: T("Measured extents; lights 30 mm (0.3 mm on paper).", "Gemessene Ausmaße; Lichter 30 mm (0,3 mm auf dem Papier)."),
    simplified: T("The tiller is one plate, the rotor has no hub, shoes rest without soles.", "Die Lenksäule ist eine Platte, der Rotor hat keine Nabe, die Schuhe ruhen ohne Sohlen."),
    omitted: T("Axles, heel rest, seat post, tiller core, basket rim, magenta hubs and soles, elbow pins.", "Achsen, Fersenstütze, Sitzstütze, Lenksäulenkern, Korbrand, magentafarbene Naben und Sohlen, Ellbogenbolzen."),
  },
  {
    essence: T("The 1:100 body: one solid per plate of the pod, four light rings with rotor, the rider of octagonal limb shells, pelvis, chest shell with proud chevron, two-tier helmet with visor band, shard prism.", "Der 1:100-Körper: je Platte der Kapsel ein Körper, vier Lichtringe mit Rotor, der Fahrer aus achteckigen Gliedschalen, Becken, Brustschale mit vorstehendem Winkel, zweistufigem Helm mit Visierband, Scherbenprisma."),
    proportions: T("Extents of the measured scooter and body at rest.", "Ausmaße des gemessenen Scooters und Körpers in Ruhe."),
    simplified: T("One solid per shell.", "Ein Körper je Schale."),
    omitted: T("Axles, posts, hubs, soles.", "Achsen, Stützen, Naben, Sohlen."),
  },
);
const twoHundred = a.sheet(200);
small(twoHundred);
twoHundred.decide(
  {
    essence: T("The pod in modules: battery, deck, shroud, one nose block with a white head light, dark seat on a magenta edge light, dark back shield, hovering cyan armrest bars, tiller plate, handlebar, hologram basket, four open light rings; the rider in modules with a magenta chest node, cyan glove bands, the raised helmet with a cyan visor band, and the shard.", "Die Kapsel in Modulen: Akku, Deck, Haube, ein Bugblock mit weißem Scheinwerfer, dunkler Sitz auf magentafarbenem Kantenlicht, dunkles Rückenschild, schwebende cyanfarbene Armlehnenbalken, Lenksäulenplatte, Lenker, Hologrammkorb, vier offene Lichtringe; der Fahrer in Modulen mit magentafarbenem Brustknoten, cyanfarbenen Handschuhbändern, dem erhabenen Helm mit cyanfarbenem Visierband und der Scherbe."),
    proportions: T("Measured extents; ring 50 mm, armrest bars 45 mm, head light 55 mm, visor band 65 mm so they print.", "Gemessene Ausmaße; Ring 50 mm, Armlehnenbalken 45 mm, Scheinwerfer 55 mm, Visierband 65 mm, damit sie drucken."),
    simplified: T("Nose, fender and bumper are one block; shoe and toe one wedge; two navy steps.", "Bug, Kotflügel und Stoßfänger sind ein Block; Schuh und Zehe ein Keil; zwei Marinestufen."),
    omitted: T("Deck light, tail light, tiller light, console, grips, rotors, shin lights, knee joints.", "Decklicht, Rücklicht, Lenksäulenlicht, Konsole, Griffe, Rotoren, Schienbeinlichter, Kniegelenke."),
  },
  {
    essence: T("The 1:200 body: one block per module of the pod, four light rings, the rider of tapered octagonal limbs, pelvis, trunk shell with proud node, helmet block with visor band, shard prism.", "Der 1:200-Körper: je Modul der Kapsel ein Block, vier Lichtringe, der Fahrer aus verjüngten achteckigen Gliedern, Becken, Rumpfschale mit vorstehendem Knoten, Helmblock mit Visierband, Scherbenprisma."),
    proportions: T("Extents of the measured scooter and body at rest.", "Ausmaße des gemessenen Scooters und Körpers in Ruhe."),
    simplified: T("One solid per module.", "Ein Körper je Modul."),
    omitted: T("Small lights, joints, fingers.", "Kleine Lichter, Gelenke, Finger."),
  },
);
const fiveHundred = a.sheet(500);
tiny(fiveHundred);
fiveHundred.decide(
  {
    essence: T("A 2.7 mm glyph: one navy pod with a dark seat and back, a tiller plate with its handlebar, a teal basket, four cyan light discs for wheels, and the seated rider as trunk shell, limb plates and a dark helmet with a cyan visor band.", "Eine 2,7 mm lange Glyphe: eine marineblaue Kapsel mit dunklem Sitz und Rücken, eine Lenksäulenplatte mit ihrem Lenker, ein petrolfarbener Korb, vier cyanfarbene Lichtscheiben als Räder und der sitzende Fahrer als Rumpfschale, Gliedplatten und dunkler Helm mit cyanfarbenem Visierband."),
    proportions: T("Measured extents; tiller 125 mm, limbs at least 110 mm wide, wheels 0.25 m discs, visor band 75 mm.", "Gemessene Ausmaße; Lenksäule 125 mm, Glieder mindestens 110 mm breit, Räder 0,25 m große Scheiben, Visierband 75 mm."),
    simplified: T("Battery, deck, shroud and nose are one pod plate; seat and back one plate; the wheel is a disc of light; forearm and hand are one plate, pelvis and chest one shell.", "Akku, Deck, Haube und Bug sind eine Kapselplatte; Sitz und Rücken eine Platte; das Rad ist eine Lichtscheibe; Unterarm und Hand sind eine Platte, Becken und Brust eine Schale."),
    omitted: T("Magenta, armrests, head light, shard, bands.", "Magenta, Armlehnen, Scheinwerfer, Scherbe, Bänder."),
  },
  {
    essence: T("The 1:500 body: pod block, seat block, tiller, handlebar, basket block, four light discs, and the rider of trunk shell, octagonal limbs, shoe wedges and helmet block with visor band.", "Der 1:500-Körper: Kapselblock, Sitzblock, Lenksäule, Lenker, Korbblock, vier Lichtscheiben und der Fahrer aus Rumpfschale, achteckigen Gliedern, Schuhkeilen und Helmblock mit Visierband."),
    proportions: T("Extents of the measured scooter and body at rest.", "Ausmaße des gemessenen Scooters und Körpers in Ruhe."),
    simplified: T("One solid per plate of the drawing.", "Ein Körper je Platte der Zeichnung."),
    omitted: T("Everything below 0.1 m.", "Alles unter 0,1 m."),
  },
);
a.write(T("Drawn and modelled by hand for the futuristic style on the rig of the asset at four scales; the scooter hangs on the chassis and the two wheel bones, the rider on the body bones, every part the same solid in the three drawings and in the body.", "Von Hand für den futuristischen Stil auf dem Rig des Assets in vier Maßstäben gezeichnet und modelliert; der Scooter hängt am Fahrgestell und an den zwei Radknochen, der Fahrer an den Körperknochen, jedes Teil derselbe Körper in den drei Zeichnungen und im Körper."));
