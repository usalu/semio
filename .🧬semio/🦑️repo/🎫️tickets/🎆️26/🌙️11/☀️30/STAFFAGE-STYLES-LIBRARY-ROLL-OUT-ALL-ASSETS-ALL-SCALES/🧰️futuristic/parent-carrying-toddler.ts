/** 🧑‍🍼️ The parent carrying a toddler, handcrafted futuristic at 1:50, 1:100, 1:200 and 1:500 (worker a): a parent in a plated parka with a lit hem, gloves of palm and finger plates and tall boots, and on the right hip a small padded pod suit of its own: octagonal shells with a cyan belt ring, mitten and bootee caps, and a little helmet with a cyan visor and a magenta beacon where the bobble sat. `sh ./🧰️run.sh ./parent-carrying-toddler.ts` writes the rendition.
 * Every part is a turned or prismatic solid on its bone (bench of worker b), the toddler on the toddler bones, so the carry, the walk and the hoist move both figures. Heights are floor heights (the rig is rooted at the hip, 0.906 m up).
 * @see ../🎚️futuristic-scale-rules.md
 */
import { Atelier, box, octagon } from "./🧰️bench-b.ts";
import type { Sheet, Text, V } from "./🧰️bench-b.ts";

const a = new Atelier("👤️humans/parent-carrying-toddler", { "hull-deep": "denim", hull: "wool", "hull-lift": "wool", holo: "still-air", visor: "skin", cyan: "wool", magenta: "knit-hat", glow: "knit-hat" });
a.datum = 0.906;
const T = (en: string, de: string): Text => ({ en, de });
const leg = { material: "denim" }, boot = { material: "leather" }, hat = { material: "knit-hat" }, glove = { material: "leather-glove" }, skin = { material: "skin" }, suit = { material: "padded-suit" }, rubber = { material: "rubber" };
const SIDES = [["l", 1], ["r", -1]] as const;
const z3 = (e: number, f: number, p: number) => [e, f, p] as const;
const HELMET: V[] = [[-0.07, 1.51], [0.065, 1.51], [0.111, 1.556], [0.111, 1.64], [0.088, 1.69], [0.04, 1.744], [-0.075, 1.744], [-0.119, 1.7], [-0.119, 1.57]];
const CHEEK: V[] = [[-0.055, 1.555], [0.075, 1.555], [0.111, 1.585], [0.111, 1.65], [0.075, 1.69], [-0.085, 1.69], [-0.11, 1.65], [-0.11, 1.585]];
const VISOR: V[] = [[0.012, 1.608], [0.116, 1.592], [0.116, 1.646], [0.094, 1.675], [0.027, 1.675]];
const CHEST: V[] = [[-0.134, 1.19], [0.15, 1.19], [0.166, 1.26], [0.166, 1.42], [0.12, 1.5], [-0.07, 1.52], [-0.115, 1.49], [-0.134, 1.43]];
const SKIRT: V[] = [[-0.14, 0.62], [0.12, 0.62], [0.149, 0.65], [0.149, 1], [-0.169, 1], [-0.169, 0.65]];
const NECK: V[] = [[-0.095, 1.47], [0.03, 1.47], [0.04, 1.58], [-0.085, 1.6]];
const BOOT: V[] = [[-0.079, 0.016], [0.138, 0.016], [0.138, 0.07], [0.06, 0.15], [-0.06, 0.15], [-0.079, 0.1]];
const TOE: V[] = [[0.125, 0.016], [0.2, 0.016], [0.217, 0.032], [0.217, 0.05], [0.125, 0.068]];
const CHEVRON: V[] = [[-0.062, 1.385], [0, 1.339], [0.062, 1.385], [0.062, 1.415], [0, 1.369], [-0.062, 1.415]];

/** ✨️ A light cut in the front view and standing proud of the chest: the body, and its three drawings. */
function chestLight(s: Sheet, outline: readonly V[], x0: number, x1: number, y0: number, y1: number, half: number): void {
  s.fore("thorax", "chest-light", "magenta", outline, x0, x1);
  s.on("elevation").strip("thorax", "chest-light", "magenta", 3.7, box(x0, y0, x1, y1));
  s.on("front").strip("thorax", "chest-light", "magenta", 3.7, outline);
  s.on("plan").strip("thorax", "chest-light", "magenta", 4.4, box(x0, -half, x1, half));
}
/** 🔷️ The companion shard hovering at the left shoulder. */
function shard(s: Sheet, r: number, y: number, tiers: boolean): void {
  const at: V = [-0.085, 0.205], h = y;
  if (tiers) s.top("thorax", "companion-keel", "holo", octagon(...at, r), h - r, h, { role: "body", taper: [0.3, 1] }).top("thorax", "companion-crown", "holo", octagon(...at, r), h, h + r, { role: "body", taper: [1, 0.3] });
  else s.top("thorax", "companion", "holo", octagon(...at, r), h - r, h + r, { role: "body" });
  s.on("elevation").pane("thorax", "companion", "holo", 8, octagon(at[0], y, r), null);
  s.on("front").pane("thorax", "companion", "holo", 8, octagon(at[1], y, r), null);
  s.on("plan").pane("thorax", "companion", "holo", 8, octagon(...at, r), null);
}

/** 👶️ The toddler pod on its own bones: `level` 0 plate, 1 panel, 2 module, 3 glyph. */
function toddler(s: Sheet, level: 0 | 1 | 2 | 3): void {
  const t = (k: number) => z3(6.5 + k, 4.5 + k, 2.9 + k);
  const mass = level >= 2 ? "hull" : "hull-lift";
  s.lathe("toddler-torso", "pod", mass, t(0.1), level === 0 ? [[0, 0.085], [0.03, 0.1], [0.24, 0.1], [0.28, 0.07]] : [[0, 0.1], [0.28, 0.085]], suit);
  if (level <= 1) s.lathe("toddler-torso", "pod-belt", "cyan", t(0.15), [[0.12, 0.104], [level === 0 ? 0.145 : 0.15, 0.104]], suit);
  if (level === 0) s.lathe("toddler-neck", "pod-neck", "hull-deep", t(0.05), [[0, 0.04], [0.05, 0.04]], suit);
  s.lathe("toddler-head", "pod-helmet", level === 3 ? "hull-deep" : "hull-lift", t(0.3), level === 0 ? [[-0.02, 0.06], [0.005, 0.09], [0.12, 0.09], [0.16, 0.06]] : level === 3 ? [[-0.02, 0.09], [0.19, 0.08]] : [[-0.02, 0.09], [0.12, 0.09], [0.16, 0.06]], hat);
  if (level <= 1) s.prism("toddler-head", "pod-visor", "cyan", t(0.35), [[0.03, -0.05], [0.03, -0.097], [0.11, -0.097], [0.125, -0.07]], -0.07, 0.07, skin).lathe("toddler-head", "pod-beacon", "magenta", t(0.4), [[0.165, 0.03], [0.205, 0.03]], hat);
  else s.lathe("toddler-head", "pod-visor", "cyan", t(0.35), level === 2 ? [[0.04, 0.095], [0.1, 0.095]] : [[0.035, 0.096], [0.11, 0.092]], level === 3 ? { ...skin, role: "body" } : skin);
  for (const side of ["l", "r"] as const) {
    const k = side === "l" ? 0 : 0.5;
    if (level === 3) {
      s.lathe(`toddler-arm-${side}`, `pod-arm-${side}`, "hull", t(0.2 + k), [[0, 0.05], [0.135, 0.05]], suit)
        .lathe(`toddler-forearm-${side}`, `pod-forearm-${side}`, "hull", t(0.21 + k), [[0, 0.05], [0.13, 0.045]], suit)
        .lathe(`toddler-thigh-${side}`, `pod-thigh-${side}`, "hull", t(-0.1 + k), [[0, 0.065], [0.18, 0.0625]], suit)
        .lathe(`toddler-shank-${side}`, `pod-shank-${side}`, "hull", t(-0.11 + k), [[0, 0.0625], [0.17, 0.055]], suit)
        .lathe(`toddler-foot-${side}`, `pod-bootee-${side}`, "hull-deep", t(-0.12 + k), [[-0.03, 0.05], [0.115, 0.05]], rubber);
      continue;
    }
    s.lathe(`toddler-arm-${side}`, `pod-arm-${side}`, "hull", t(0.2 + k), [[0.01, 0.042], [0.135, 0.04]], suit)
      .lathe(`toddler-forearm-${side}`, `pod-forearm-${side}`, mass, t(0.21 + k), level === 0 ? [[0, 0.038], [0.11, 0.036]] : [[0, 0.04], [0.16, 0.036]], suit)
      .lathe(`toddler-thigh-${side}`, `pod-thigh-${side}`, "hull", t(-0.1 + k), [[0, 0.062], [0.18, 0.055]], suit)
      .lathe(`toddler-shank-${side}`, `pod-shank-${side}`, mass, t(-0.11 + k), [[0, 0.052], [0.17, 0.048]], suit);
    if (level <= 2) s.lathe(`toddler-foot-${side}`, `pod-bootee-${side}`, "hull-deep", t(-0.12 + k), [[-0.02, 0.04], [0.09, 0.04], [0.115, 0.03]], rubber);
    if (level === 0) s.lathe(`toddler-hand-${side}`, `pod-mitten-${side}`, "hull-deep", t(0.22 + k), [[0, 0.036], [0.05, 0.04], [0.075, 0.03]], suit);
  }
}

/** 🧍️ 1:50 (plate level) and 1:100 (panel level). */
function detailed(s: Sheet, fine: boolean): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 7.5;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull-deep", z3(zl, 2, 2), fine ? [[0.02, 0.096], [0.06, 0.1], [0.36, 0.074], [0.385, 0.06]] : [[0.02, 0.1], [0.385, 0.068]], { far, ...leg })
      .lathe(`shank-${side}`, `knee-joint-${side}`, "hull-deep", z3(zl - 0.2, 1.8, 1.4), [[-0.03, 0.054], [0.035, 0.054]], { far, ...leg })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(zl + 0.1, 2.1, 1.5), fine ? [[0.035, 0.066], [0.12, 0.072], [0.29, 0.056]] : [[0.035, 0.07], [0.12, 0.072], [0.4, 0.056]], { far, ...(fine ? leg : boot) })
      .prism(`shank-${side}`, `shin-light-${side}`, "cyan", z3(zl + 0.3, 2.3, 1.7), fine ? [[0.1, 0.068], [0.1, 0.084], [0.27, 0.066], [0.27, 0.052]] : [[0.1, 0.064], [0.1, 0.086], [0.27, 0.07], [0.27, 0.048]], fine ? -0.012 : -0.015, fine ? 0.012 : 0.015, leg)
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", z3(zl + 0.4, 2.4, 1), fine ? BOOT : [[-0.079, 0], [0.138, 0], [0.138, 0.07], [0.06, 0.15], [-0.06, 0.15], [-0.079, 0.1]], w * 0.039, w * 0.144, boot)
      .slab(`toe-${side}`, `toe-${side}`, "hull-deep", z3(zl + 0.45, 2.5, 1.1), fine ? TOE : [[0.125, 0], [0.217, 0], [0.217, 0.05], [0.125, 0.068]], w * 0.039, w * 0.144, boot)
      .lathe(`upper-arm-${side}`, `arm-${side}`, "hull", z3(za, 4, 2.4), fine ? [[0.066, 0.056], [0.29, 0.05], [0.31, 0.034]] : [[0.066, 0.056], [0.31, 0.048]], { far })
      .lathe(`upper-arm-${side}`, `pauldron-${side}`, "hull-lift", z3(za + 0.3, 4.3, 5), fine ? [[-0.034, 0.042], [-0.01, 0.067], [0.05, 0.067], [0.08, 0.042]] : [[-0.034, 0.067], [0.08, 0.067]], { far })
      .lathe(`forearm-${side}`, `glove-${side}`, "hull-lift", z3(za + 0.1, 4.1, 2.5), fine ? [[0.016, 0.046], [0.08, 0.052], [0.21, 0.046], [0.24, 0.036]] : [[-0.03, 0.042], [0.08, 0.052], [0.24, 0.04]], { far, ...glove })
      .lathe(`forearm-${side}`, `glove-light-${side}`, "cyan", z3(za + 0.2, 4.2, 2.6), fine ? [[0.1, 0.0535], [0.126, 0.0525]] : [[0.1, 0.054], [0.13, 0.0525]], glove)
      .prism(`hand-${side}`, `palm-${side}`, "hull-deep", z3(za + 0.05, 4.05, 2.3), [[-0.005, -0.036], [-0.005, 0.036], [0.06, 0.04], [0.098, 0.036], [0.098, -0.036]], -0.02, 0.02, { far, ...glove })
      .prism(`fingers-${side}`, `fingers-${side}`, "hull", z3(za + 0.06, 4.06, 2.31), fine ? [[0, -0.034], [0, 0.034], [0.047, 0.03], [0.047, -0.03]] : [[0, -0.034], [0, 0.034], [0.09, 0.02], [0.09, -0.024]], -0.018, 0.018, { far, ...glove });
    if (fine)
      s.lathe(`shank-${side}`, `boot-shaft-${side}`, "hull-deep", z3(zl + 0.15, 2.15, 1.55), [[0.28, 0.064], [0.4, 0.058]], { far, ...boot })
        .slab(`foot-${side}`, `sole-${side}`, "magenta", z3(zl + 0.5, 2.6, 0.9), box(-0.081, 0, 0.136, 0.018), w * 0.036, w * 0.147, boot)
        .slab(`toe-${side}`, `toe-sole-${side}`, "magenta", z3(zl + 0.55, 2.65, 0.95), box(0.125, 0, 0.211, 0.018), w * 0.036, w * 0.147, boot)
        .lathe(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", z3(za - 0.2, 3.8, 2.2), [[-0.03, 0.038], [0.03, 0.038]], { far })
        .prism(`fingertips-${side}`, `fingertips-${side}`, "hull", z3(za + 0.07, 4.07, 2.32), [[0, -0.03], [0, 0.03], [0.035, 0.024], [0.05, 0.01], [0.05, -0.02]], -0.018, 0.018, { far, ...glove })
        .prism(`thumbtip-${side}`, `thumb-${side}`, "hull", z3(za + 0.12, 4.12, 2.35), [[-0.03, -0.012], [-0.03, 0.012], [0.03, 0.01], [0.03, -0.01]], -0.011, 0.011, { far, ...glove });
  }
  s.slab("pelvis", "parka-skirt", "hull", z3(3, 3, 3.5), SKIRT, -0.2, 0.2)
    .slab("pelvis", "hem-light", "cyan", z3(3.1, 3.1, 3.4), box(-0.173, 0.64, 0.153, fine ? 0.664 : 0.67), -0.204, 0.204)
    .slab("lumbar", "waist", "hull", z3(3.2, 3.2, 3.6), [[-0.13, 1], [0.136, 1], [0.138, 1.19], [-0.132, 1.19]], -0.176, 0.176)
    .slab("neck", "neck", "hull-deep", z3(3.3, 3.3, 4.6), NECK, -0.056, 0.056, hat)
    .slab("thorax", "chest", "hull-lift", z3(3.5, 3.5, 4), CHEST, -0.17, 0.17)
    .slab("thorax", "spine-light", "cyan", z3(3.7, 3.4, 4.4), box(-0.148, 1.27, -0.132, 1.42), -0.03, 0.03)
    .slab("head", "helmet", "hull-lift", z3(4, 6, 6), HELMET, -0.055, 0.055, hat)
    .slab("head", "helmet-cheeks", "hull-lift", z3(4.05, 6.05, 5.9), CHEEK, -0.091, 0.091, hat)
    .slab("head", "visor", "cyan", z3(4.2, 6.2, 6.2), VISOR, -0.095, 0.095, skin);
  chestLight(s, CHEVRON, fine ? 0.16 : 0.15, fine ? 0.176 : 0.172, 1.339, 1.415, 0.062);
  shard(s, 0.032, 1.585, fine);
  toddler(s, fine ? 0 : 1);
}

/** 🧍️ 1:200 (module level). */
function small(s: Sheet): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 7.5;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull-deep", z3(zl, 2, 2), [[0.02, 0.098], [0.4, 0.068]], { far, ...leg })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(zl + 0.1, 2.1, 1.5), [[0, 0.072], [0.4, 0.056]], { far, ...leg })
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", z3(zl + 0.4, 2.4, 1), [[-0.079, 0], [0.138, 0], [0.138, 0.07], [0.06, 0.15], [-0.079, 0.15]], w * 0.039, w * 0.144, boot)
      .slab(`toe-${side}`, `toe-${side}`, "hull-deep", z3(zl + 0.45, 2.5, 1.1), [[0.125, 0], [0.217, 0], [0.217, 0.05], [0.125, 0.068]], w * 0.039, w * 0.144, boot)
      .lathe(`upper-arm-${side}`, `arm-${side}`, "hull", z3(za + 0.3, 4.3, 5), [[-0.03, 0.046], [-0.008, 0.067], [0.05, 0.067], [0.08, 0.054], [0.316, 0.046]], { far })
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", z3(za + 0.1, 4.1, 2.5), [[0, 0.05], [0.248, 0.04]], { far, ...glove })
      .lathe(`forearm-${side}`, `glove-light-${side}`, "cyan", z3(za + 0.2, 4.2, 2.6), [[0.1, 0.0485], [0.14, 0.047]], glove)
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", z3(za, 4, 2.3), [[0, -0.036], [0, 0.036], [0.15, 0.022], [0.15, -0.03]], -0.02, 0.02, { far, ...glove });
  }
  s.slab("pelvis", "parka-skirt", "hull-deep", z3(3, 3, 3.5), SKIRT, -0.2, 0.2)
    .slab("neck", "neck", "hull-deep", z3(3.3, 3.3, 4.6), NECK, -0.056, 0.056, hat)
    .slab("thorax", "trunk", "hull", z3(3.5, 3.5, 4), [[-0.134, 1], [0.14, 1], [0.166, 1.26], [0.166, 1.42], [0.12, 1.5], [-0.07, 1.52], [-0.115, 1.49], [-0.134, 1.43]], -0.176, 0.176)
    .slab("head", "helmet", "hull-lift", z3(4, 6, 6), [[-0.07, 1.51], [0.065, 1.51], [0.111, 1.556], [0.111, 1.64], [0.04, 1.744], [-0.075, 1.744], [-0.119, 1.7], [-0.119, 1.57]], -0.091, 0.091, hat)
    .slab("head", "visor", "cyan", z3(4.2, 6.2, 6.2), box(0.015, 1.598, 0.116, 1.664), -0.096, 0.096, skin);
  chestLight(s, octagon(0, 1.37, 0.03), 0.15, 0.184, 1.34, 1.4, 0.03);
  shard(s, 0.035, 1.6, false);
  toddler(s, 2);
}

/** 🧍️ 1:500 (glyph level). */
function tiny(s: Sheet): void {
  for (const [side, w] of SIDES) {
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", z3(2, 2, 2), [[0.02, 0.098], [0.4, 0.07]], leg)
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(2.1, 2.1, 1.5), [[0, 0.072], [0.4, 0.0625]], leg)
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", z3(2.4, 2.4, 1), [[-0.079, 0], [0.217, 0], [0.217, 0.05], [0.08, 0.15], [-0.079, 0.15]], w * 0.03, w * 0.15, boot)
      .lathe(`upper-arm-${side}`, `arm-${side}`, "hull", z3(side === "l" ? 1.1 : 7.6, 4.1, 2.5), [[-0.03, 0.067], [0.316, 0.058]])
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", z3(side === "l" ? 1 : 7.5, 4, 2.4), [[0, 0.056], [0.38, 0.046]], glove);
  }
  s.slab("pelvis", "parka-skirt", "hull-deep", z3(3, 3, 3.5), box(-0.169, 0.62, 0.149, 1), -0.2, 0.2)
    .slab("thorax", "trunk", "hull", z3(3.5, 3.5, 4), [[-0.134, 1], [0.14, 1], [0.166, 1.26], [0.166, 1.43], [0.09, 1.5], [-0.08, 1.5], [-0.134, 1.44]], -0.18, 0.18)
    .slab("head", "helmet", "hull-deep", z3(4, 6, 6), [[-0.065, 1.48], [0.056, 1.48], [0.111, 1.535], [0.111, 1.69], [0.056, 1.744], [-0.065, 1.744], [-0.119, 1.69], [-0.119, 1.535]], -0.091, 0.091, hat)
    .slab("head", "visor", "cyan", z3(4.2, 6.2, 6.2), box(0, 1.59, 0.117, 1.665), -0.096, 0.096, { ...skin, role: "body" });
  toddler(s, 3);
}

const fifty = a.sheet(50);
detailed(fifty, true);
fifty.decide(
  {
    essence: T("A parent of plates with a small pod on the right hip: a navy parka whose skirt ends in a hem of cyan light, waist ring, stepped chest shell with the magenta chevron and a spine light, shoulder plates, gloves of gauntlet, palm, finger and fingertip plates and a thumb, trouser shells over tall dark boots on magenta soles, a helmet whose face is a cyan visor, and the companion shard; the toddler is a padded pod suit of octagonal shells with a cyan belt ring, mitten and bootee caps and a little helmet with a cyan visor and a magenta beacon on top.", "Ein Elternteil aus Platten mit einer kleinen Kapsel auf der rechten Hüfte: ein marineblauer Parka, dessen Schoß in einem Saum aus cyanfarbenem Licht endet, Taillenring, gestufte Brustschale mit magentafarbenem Winkel und Rückenlicht, Schulterplatten, Handschuhe aus Stulpe, Handflächen-, Finger- und Fingerspitzenplatten und einem Daumen, Hosenschalen über hohen dunklen Stiefeln auf magentafarbenen Sohlen, ein Helm, dessen Gesicht ein cyanfarbenes Visier ist, und die Begleitscherbe; das Kleinkind ist ein gepolsterter Kapselanzug aus achteckigen Schalen mit cyanfarbenem Gürtelring, Fäustlings- und Stiefelkappen und einem kleinen Helm mit cyanfarbenem Visier und einem magentafarbenen Leuchtfeuer obenauf."),
    proportions: T("Parent 1.74 m, toddler 0.86 m from bootee to beacon, 0.53 m across both: the measured pair; nothing is exaggerated.", "Elternteil 1,74 m, Kleinkind 0,86 m von der Stiefelkappe bis zum Leuchtfeuer, 0,53 m über beide: das gemessene Paar; nichts ist überzeichnet."),
    simplified: T("Limbs of both figures are turned shells about their bones (circles in plan); parka and chest are plates cut in the side view; the toddler's face is one visor plate.", "Die Glieder beider Figuren sind um ihre Knochen gedrehte Schalen (im Grundriss Kreise); Parka und Brust sind in der Seitenansicht geschnittene Platten; das Gesicht des Kleinkinds ist eine Visierplatte."),
    omitted: T("Faces, hair, scarf, hat pattern, zips, single fingers.", "Gesichter, Haare, Schal, Mützenmuster, Reißverschlüsse, einzelne Finger."),
  },
  {
    essence: T("The pair as rigid shells: parka skirt with a proud hem band, waist, chest shell with proud chevron and spine light, octagonal shoulder plates, arm and glove shells with a cyan band, palm, finger, fingertip and thumb plates on the hand bones, octagonal legs with knee pins, shin lights and boot shafts, boots on magenta soles, a two-tier helmet with visor band, the shard of keel and crown; the toddler pod of octagonal torso, belt ring, neck, helmet, visor plate, beacon, arm, forearm, mitten, thigh, shin and bootee shells on the toddler bones.", "Das Paar als starre Schalen: Parkaschoß mit vorstehendem Saumband, Taille, Brustschale mit vorstehendem Winkel und Rückenlicht, achteckige Schulterplatten, Arm- und Handschuhschalen mit cyanfarbenem Band, Handflächen-, Finger-, Fingerspitzen- und Daumenplatten auf den Handknochen, achteckige Beine mit Kniebolzen, Schienbeinlichtern und Stiefelschäften, Stiefel auf magentafarbenen Sohlen, ein zweistufiger Helm mit Visierband, die Scherbe aus Kiel und Krone; die Kleinkindkapsel aus achteckigem Rumpf, Gürtelring, Hals, Helm, Visierplatte, Leuchtfeuer, Arm-, Unterarm-, Fäustlings-, Oberschenkel-, Schienbein- und Stiefelkappenschalen auf den Kleinkindknochen."),
    proportions: T("Extents of the measured bodies at rest; every turned shell is an octagon of the drawn width.", "Ausmaße der gemessenen Körper in Ruhe; jede gedrehte Schale ist ein Achteck der gezeichneten Breite."),
    simplified: T("Parka and chest are chamfered in the side view only; the helmet gets its front chamfer from two tiers.", "Parka und Brust sind nur in der Seitenansicht gefast; der Helm erhält seine Frontfase aus zwei Stufen."),
    omitted: T("Faces, hair, single fingers.", "Gesichter, Haare, einzelne Finger."),
  },
);
const hundred = a.sheet(100);
detailed(hundred, false);
hundred.decide(
  {
    essence: T("The pair at panel level: parka skirt with hem light, waist, chest shell with chevron and spine light, shoulder plates, glove shells with band, palm and finger plates, legs with shin lights running into tall boots, visor helmet, shard; the toddler pod with belt ring, helmet, visor plate and magenta beacon, two shells an arm, thigh, shin and bootee.", "Das Paar auf Paneelebene: Parkaschoß mit Saumlicht, Taille, Brustschale mit Winkel und Rückenlicht, Schulterplatten, Handschuhschalen mit Band, Handflächen- und Fingerplatten, Beine mit Schienbeinlichtern, die in hohe Stiefel laufen, Visierhelm, Scherbe; die Kleinkindkapsel mit Gürtelring, Helm, Visierplatte und magentafarbenem Leuchtfeuer, je Arm zwei Schalen, Oberschenkel, Schienbein und Stiefelkappe."),
    proportions: T("Measured statures and widths; lights 30 mm (0.3 mm on paper).", "Gemessene Körperhöhen und Breiten; Lichter 30 mm (0,3 mm auf dem Papier)."),
    simplified: T("Shin and boot shaft are one shell, fingers and fingertips one plate, the toddler's forearm takes the mitten.", "Schienbein und Stiefelschaft sind eine Schale, Finger und Fingerspitzen eine Platte, der Unterarm des Kleinkinds nimmt den Fäustling auf."),
    omitted: T("Magenta soles, thumbs, elbow pins, the toddler's neck.", "Magentafarbene Sohlen, Daumen, Ellbogenbolzen, der Hals des Kleinkinds."),
  },
  {
    essence: T("The 1:100 body: one octagonal shell per limb segment of both figures, parka skirt with hem band, waist, chest shell with proud chevron, spine light, shoulder plates, palm and finger plates, boots, two-tier helmet with visor band, shard prism, toddler pod with belt ring, helmet, visor plate and beacon.", "Der 1:100-Körper: je Gliedabschnitt beider Figuren eine achteckige Schale, Parkaschoß mit Saumband, Taille, Brustschale mit vorstehendem Winkel, Rückenlicht, Schulterplatten, Handflächen- und Fingerplatten, Stiefel, zweistufiger Helm mit Visierband, Scherbenprisma, Kleinkindkapsel mit Gürtelring, Helm, Visierplatte und Leuchtfeuer."),
    proportions: T("Extents of the measured bodies at rest.", "Ausmaße der gemessenen Körper in Ruhe."),
    simplified: T("One solid per shell.", "Ein Körper je Schale."),
    omitted: T("Soles, thumbs, pins.", "Sohlen, Daumen, Bolzen."),
  },
);
const twoHundred = a.sheet(200);
small(twoHundred);
twoHundred.decide(
  {
    essence: T("The pair in modules: a dark parka skirt, one trunk shell with a magenta chest node, arm with shoulder step, forearm with a cyan band, block hands, shin, boot and toe, the raised helmet with a cyan visor band, the shard; the toddler as a pod, a helmet ringed by a cyan visor band, and two shells an arm and a leg.", "Das Paar in Modulen: ein dunkler Parkaschoß, eine Rumpfschale mit magentafarbenem Brustknoten, Arm mit Schulterstufe, Unterarm mit cyanfarbenem Band, Blockhände, Schienbein, Stiefel und Zehe, der erhabene Helm mit cyanfarbenem Visierband, die Scherbe; das Kleinkind als Kapsel, ein Helm mit umlaufendem cyanfarbenem Visierband und je Arm und Bein zwei Schalen."),
    proportions: T("Measured statures and widths; visor bands 60–66 mm, chest node 60 mm, glove band 40 mm so they print.", "Gemessene Körperhöhen und Breiten; Visierbänder 60–66 mm, Brustknoten 60 mm, Handschuhband 40 mm, damit sie drucken."),
    simplified: T("Waist and chest are one shell, two navy steps and the parent's helmet raised; the toddler's visor is a ring round its helmet.", "Taille und Brust sind eine Schale, zwei Marinestufen und der Helm des Elternteils erhaben; das Visier des Kleinkinds ist ein Ring um seinen Helm."),
    omitted: T("Hem light, spine light, shin lights, beacon, belt ring, mittens, fingers.", "Saumlicht, Rückenlicht, Schienbeinlichter, Leuchtfeuer, Gürtelring, Fäustlinge, Finger."),
  },
  {
    essence: T("The 1:200 body: skirt block, trunk shell with proud chest node, tapered octagonal limbs, block hands, boot and toe wedges, helmet block with visor band, shard prism, toddler pod with helmet, visor ring and limb shells.", "Der 1:200-Körper: Schoßblock, Rumpfschale mit vorstehendem Brustknoten, verjüngte achteckige Glieder, Blockhände, Stiefel- und Zehenkeile, Helmblock mit Visierband, Scherbenprisma, Kleinkindkapsel mit Helm, Visierring und Gliedschalen."),
    proportions: T("Extents of the measured bodies at rest.", "Ausmaße der gemessenen Körper in Ruhe."),
    simplified: T("One solid per module.", "Ein Körper je Modul."),
    omitted: T("Joints, small lights, fingers.", "Gelenke, kleine Lichter, Finger."),
  },
);
const fiveHundred = a.sheet(500);
tiny(fiveHundred);
fiveHundred.decide(
  {
    essence: T("A 3.5 mm navy glyph with a second small one on its hip: a dark chamfered helmet with a cyan visor band over a trunk shell and a dark skirt, arm and leg plates and boots; the toddler as a pod with a dark helmet ringed by its own cyan visor band and plate limbs.", "Eine 3,5 mm große marineblaue Glyphe mit einer zweiten kleinen auf der Hüfte: ein dunkler gefaster Helm mit cyanfarbenem Visierband über einer Rumpfschale und einem dunklen Schoß, Arm- und Beinplatten und Stiefel; das Kleinkind als Kapsel mit dunklem Helm, den sein eigenes cyanfarbenes Visierband umläuft, und Plattengliedern."),
    proportions: T("Measured statures; the parent's limbs at least 110 mm, the toddler's at least 100 mm wide (0.2 mm on paper), visor bands 75 mm.", "Gemessene Körperhöhen; die Glieder des Elternteils mindestens 110 mm, die des Kleinkinds mindestens 100 mm breit (0,2 mm auf dem Papier), Visierbänder 75 mm."),
    simplified: T("Forearm and hand are one plate, necks go into helmets and trunks, far limbs take the navy of the near ones; the toddler's hands go into its forearms.", "Unterarm und Hand sind eine Platte, die Hälse gehen in Helmen und Rümpfen auf, ferne Glieder tragen das Marineblau der nahen; die Hände des Kleinkinds gehen in seinen Unterarmen auf."),
    omitted: T("Magenta, shard, bands, hands.", "Magenta, Scherbe, Bänder, Hände."),
  },
  {
    essence: T("The 1:500 body: helmet block with visor band, trunk shell, skirt block, tapered octagonal limbs, boot wedges, and the toddler pod with helmet, visor ring and limb shells.", "Der 1:500-Körper: Helmblock mit Visierband, Rumpfschale, Schoßblock, verjüngte achteckige Glieder, Stiefelkeile und die Kleinkindkapsel mit Helm, Visierring und Gliedschalen."),
    proportions: T("Extents of the measured bodies at rest.", "Ausmaße der gemessenen Körper in Ruhe."),
    simplified: T("One solid per plate of the drawing.", "Ein Körper je Platte der Zeichnung."),
    omitted: T("Everything below 0.1 m.", "Alles unter 0,1 m."),
  },
);
a.write(T("Drawn and modelled by hand for the futuristic style on the rig of the asset at four scales; every part is a turned or prismatic solid on its bone, the toddler on the toddler bones, the same in the three drawings and in the body.", "Von Hand für den futuristischen Stil auf dem Rig des Assets in vier Maßstäben gezeichnet und modelliert; jedes Teil ist ein gedrehter oder prismatischer Körper auf seinem Knochen, das Kleinkind auf den Kleinkindknochen, derselbe in den drei Zeichnungen und im Körper."));
