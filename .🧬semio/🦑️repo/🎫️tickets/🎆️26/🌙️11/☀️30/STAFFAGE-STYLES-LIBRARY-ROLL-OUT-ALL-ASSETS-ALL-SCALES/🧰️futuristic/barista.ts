/** ☕️ The barista, handcrafted futuristic at 1:50, 1:100, 1:200 and 1:500: a slim plated exo-suit under a projected hologram apron tied with a magenta light band, a helmet with a cyan visor and a top-knot module, a faceted cup whose crema glows under a hovering steam shard, and a teal steel jug. `bun barista.ts` writes the rendition. */
import { Atelier, both, box, flip, mirror, octagon, sides } from "./🧰️bench-b.ts";
import { panel } from "./figure-panels.ts";
import type { Scale, Sheet, V } from "./🧰️bench-b.ts";

const a = new Atelier("👤️humans/barista", { "hull-deep": "cotton-jersey", hull: "cotton-jersey", "hull-lift": "cotton-jersey", holo: "waxed-canvas", visor: "stainless-steel", cyan: "cotton-underwear", magenta: "waxed-canvas", glow: "porcelain" });
const leg = { material: "denim" }, shoe = { material: "canvas-sneaker" }, head = { material: "hair" }, skin = { material: "skin" }, china = { material: "porcelain" }, steel = { material: "stainless-steel" };
const SIDES = [["l", 1], ["r", -1]] as const;

const THIGH: V[] = [[-0.088, 0.925], [0.075, 0.925], [0.097, 0.895], [0.066, 0.535], [0.048, 0.518], [-0.05, 0.518], [-0.066, 0.535], [-0.094, 0.875]];
const SHANK: V[] = [[-0.053, 0.472], [0.048, 0.472], [0.055, 0.42], [0.04, 0.108], [0.026, 0.093], [-0.044, 0.093], [-0.058, 0.108], [-0.079, 0.355], [-0.069, 0.437]];
const KNEE: V[] = [[0.02, 0.54], [0.057, 0.522], [0.064, 0.474], [0.049, 0.449], [0.02, 0.458]];
const BOOT: V[] = [[-0.064, 0], [0.15, 0], [0.15, 0.04], [0.068, 0.098], [-0.05, 0.098], [-0.064, 0.083]];
const TOE: V[] = [[0.15, 0], [0.2, 0], [0.214, 0.014], [0.214, 0.03], [0.15, 0.04]];
const CHEST: V[] = [[-0.126, 1.178], [0.1, 1.178], [0.116, 1.23], [0.116, 1.385], [0.084, 1.452], [-0.058, 1.468], [-0.112, 1.44], [-0.129, 1.385], [-0.129, 1.25]];
const CHEST_FRONT: V[] = both([[0.118, 1.178], [0.14, 1.25], [0.14, 1.4], [0.116, 1.452], [0.066, 1.484]]);
const BIB_FRONT: V[] = both([[0.118, 1.092], [0.118, 1.352], [0.07, 1.4]]);
const NECK: V[] = [[-0.052, 1.452], [0.03, 1.452], [0.062, 1.565], [-0.02, 1.565]];
const HELMET: V[] = [[-0.03, 1.508], [0.096, 1.508], [0.14, 1.553], [0.14, 1.64], [0.119, 1.685], [0.071, 1.729], [-0.035, 1.729], [-0.083, 1.68], [-0.083, 1.568]];
const HELMET_FRONT: V[] = both([[0.046, 1.508], [0.08, 1.558], [0.08, 1.67], [0.046, 1.729]]);
const HELMET_PLAN: V[] = sides([[0.14, 0.046], [0.106, 0.08], [-0.04, 0.08], [-0.083, 0.04]]);
const VISOR: V[] = [[0.036, 1.607], [0.14, 1.591], [0.14, 1.642], [0.119, 1.672], [0.051, 1.672]];
const VISOR_FRONT: V[] = both([[0, 1.582], [0.08, 1.606], [0.08, 1.646], [0.059, 1.672]]);
const VISOR_PLAN: V[] = [[0.14, -0.046], [0.14, 0.046], [0.106, 0.08], [0.086, 0.08], [0.113, 0.04], [0.113, -0.04], [0.086, -0.08], [0.106, -0.08]];
const VISOR_WRAP: V[] = [[0.145, -0.048], [0.145, 0.048], [0.109, 0.085], [0.06, 0.085], [0.06, 0.068], [0.1, 0.068], [0.125, 0.04], [0.125, -0.04], [0.1, -0.068], [0.06, -0.068], [0.06, -0.085], [0.109, -0.085]];

/** 🧍️ The figure at 1:50 and 1:100: one plate per segment with open joints; 1:100 merges the abdomen rings, the knee caps, the fingers and drops the seams and the small lights. */
function detailed(s: Sheet, L: Scale): void {
  const fine = L === 50;
  s.on("elevation");
  for (const [side, far] of [["l", true], ["r", false]] as const) {
    const z = far ? 2 : 5;
    const plate = far ? "hull-deep" : "hull", lift = far ? "hull" : "hull-lift";
    s.plate(`thigh-${side}`, `thigh-${side}`, plate, z, THIGH)
      .plate(`shank-${side}`, `knee-joint-${side}`, "hull-deep", z - 0.2, box(-0.048, 0.452, 0.044, 0.532))
      .plate(`shank-${side}`, `shank-${side}`, plate, z + 0.1, SHANK)
      .plate(`foot-${side}`, `boot-${side}`, "hull-deep", z + 0.4, BOOT)
      .plate(`toe-${side}`, `toe-${side}`, "hull-deep", z + 0.45, TOE)
      .pane(`thigh-${side}`, `skirt-${side}`, "holo", z + 0.6, [[0.07, 0.925], [0.105, 0.925], [0.105, 0.505], [0.085, 0.505]], null);
    if (fine) s.plate(`shank-${side}`, `knee-${side}`, lift, z + 0.2, KNEE).strip(`shank-${side}`, `shank-light-${side}`, "cyan", z + 0.3, [[-0.021, 0.395], [0.002, 0.395], [-0.002, 0.16], [-0.017, 0.16]]).strip(`foot-${side}`, `sole-${side}`, "magenta", z + 0.5, box(-0.05, 0, 0.14, 0.018));
  }
  s.plate("pelvis", "pelvis", "hull-deep", 3, box(-0.113, 0.845, 0.095, 0.995, 0.03)).pane("pelvis", "skirt-top", "holo", 5.7, [[0.093, 0.93], [0.105, 0.93], [0.105, 1.072], [0.093, 1.072]], null);
  if (fine) s.plate("lumbar", "abdomen-0", "hull", 3.2, [[-0.112, 1.003], [0.088, 1.003], [0.093, 1.075], [-0.117, 1.075]]).plate("lumbar", "abdomen-1", "hull", 3.2, [[-0.119, 1.09], [0.097, 1.09], [0.102, 1.162], [-0.124, 1.162]]);
  else s.plate("lumbar", "abdomen", "hull", 3.2, [[-0.112, 1.003], [0.088, 1.003], [0.102, 1.162], [-0.124, 1.162]]);
  s.strip("lumbar", "tie", "magenta", 3.9, fine ? box(-0.122, 1.076, 0.108, 1.089) : box(-0.124, 1.068, 0.11, 1.096))
    .plate("neck", "neck", "hull-deep", 3.3, NECK)
    .plate("torso", "chest", "hull-lift", 3.5, CHEST)
    .strip("torso", "spine-light", "cyan", 3.7, box(-0.129, 1.26, -0.11, 1.38))
    .pane("torso", "bib", "holo", 3.8, [[0.102, 1.092], [0.13, 1.092], [0.13, 1.4], [0.116, 1.4], [0.116, 1.23], [0.1, 1.178]], null)
    .plate("head", "helmet", "hull-lift", 4, HELMET)
    .strip("head", "visor", "cyan", 4.2, VISOR);
  if (fine) s.strip("head", "comm", "magenta", 4.3, octagon(-0.01, 1.61, 0.02)).seam("head", "helmet-seam", "cyan", 4.1, [[-0.083, 1.64], [-0.02, 1.67], [0.02, 1.729]]);

  s.on("front");
  const each = (name: string, bone: string, swatch: string, z: number, points: readonly V[], kind: "plate" | "strip" = "plate") => {
    s[kind](`${bone}-l`, `${name}-l`, swatch, z, points);
    s[kind](`${bone}-r`, `${name}-r`, swatch, z, mirror(points));
  };
  each("thigh", "thigh", "hull", 2, [[0.012, 0.925], [0.16, 0.925], [0.174, 0.875], [0.142, 0.535], [0.128, 0.518], [0.044, 0.518], [0.03, 0.535], [0.006, 0.8]]);
  each("knee-joint", "shank", "hull-deep", 1.8, box(0.044, 0.452, 0.128, 0.532));
  each("shank", "shank", "hull", 2.1, [[0.04, 0.472], [0.132, 0.472], [0.138, 0.4], [0.12, 0.108], [0.108, 0.093], [0.062, 0.093], [0.05, 0.108], [0.034, 0.36]]);
  each("boot", "foot", "hull-deep", 2.4, [[0.036, 0], [0.137, 0], [0.137, 0.05], [0.115, 0.098], [0.056, 0.098], [0.036, 0.06]]);
  each("toe", "toe", "hull-deep", 2.5, box(0.044, 0, 0.13, 0.042, [0, 0, 0.012, 0.012]));
  if (fine) {
    each("knee", "shank", "hull-lift", 2.2, box(0.052, 0.449, 0.122, 0.537, 0.02));
    each("shank-light", "shank", "cyan", 2.3, box(0.076, 0.16, 0.096, 0.395), "strip");
    each("sole", "toe", "magenta", 2.6, box(0.06, 0, 0.114, 0.018), "strip");
  }
  s.pane("thigh-l", "skirt-l", "holo", 2.8, [[0.004, 0.925], [0.166, 0.925], [0.166, 0.52], [0.151, 0.505], [0.004, 0.505]], null)
    .pane("thigh-r", "skirt-r", "holo", 2.8, mirror([[0.004, 0.925], [0.166, 0.925], [0.166, 0.52], [0.151, 0.505], [0.004, 0.505]]), null)
    .plate("pelvis", "pelvis", "hull-deep", 1, both([[0.062, 0.83], [0.15, 0.895], [0.156, 0.995]]))
    .pane("pelvis", "skirt-top", "holo", 2.9, both([[0.166, 0.93], [0.15, 1.072]]), null);
  if (fine) s.plate("lumbar", "abdomen-0", "hull", 3, both([[0.126, 1.003], [0.122, 1.075]])).plate("lumbar", "abdomen-1", "hull", 3, both([[0.118, 1.09], [0.123, 1.162]]));
  else s.plate("lumbar", "abdomen", "hull", 3, both([[0.126, 1.003], [0.118, 1.085], [0.123, 1.162]]));
  s.plate("neck", "neck", "hull-deep", 3.1, box(-0.045, 1.452, 0.045, 1.565))
    .plate("torso", "chest", "hull-lift", 3.5, CHEST_FRONT)
    .pane("torso", "bib", "holo", 3.8, BIB_FRONT, fine ? "scanline" : null)
    .strip("lumbar", "tie", "magenta", 3.9, fine ? box(-0.13, 1.076, 0.13, 1.089) : box(-0.13, 1.068, 0.13, 1.096))
    .plate("head", "helmet", "hull-lift", 6, HELMET_FRONT)
    .strip("head", "visor", "cyan", 6.2, VISOR_FRONT);
  if (fine) s.seam("head", "helmet-seam", "cyan", 6.1, [[0, 1.672], [0, 1.729]]).seam("torso", "halter-l", "cyan", 3.85, [[0.07, 1.4], [0.04, 1.478]]).seam("torso", "halter-r", "cyan", 3.85, [[-0.07, 1.4], [-0.04, 1.478]]).seam("torso", "pocket", "cyan", 3.86, [[-0.062, 1.215], [-0.062, 1.14], [0.062, 1.14], [0.062, 1.215]]).seam("thigh-l", "hem-l", "cyan", 2.85, [[0.012, 0.535], [0.158, 0.535]]).seam("thigh-r", "hem-r", "cyan", 2.85, [[-0.158, 0.535], [-0.012, 0.535]]);

  s.on("plan");
  const pair = (name: string, bone: string, swatch: string, z: number, points: readonly V[], kind: "plate" | "strip" | "pane" = "plate") => {
    if (kind === "pane") {
      s.pane(`${bone}-l`, `${name}-l`, swatch, z, points, null).pane(`${bone}-r`, `${name}-r`, swatch, z, flip(points), null);
      return;
    }
    s[kind](`${bone}-l`, `${name}-l`, swatch, z, points);
    s[kind](`${bone}-r`, `${name}-r`, swatch, z, flip(points));
  };
  pair("boot", "foot", "hull-deep", 1, [[-0.064, 0.049], [-0.05, 0.036], [0.15, 0.036], [0.15, 0.137], [-0.05, 0.137], [-0.064, 0.122]]);
  pair("toe", "toe", "hull-deep", 1.1, [[0.15, 0.044], [0.196, 0.044], [0.214, 0.06], [0.214, 0.114], [0.196, 0.13], [0.15, 0.13]]);
  if (fine) pair("sole", "toe", "magenta", 1.2, box(0.184, 0.064, 0.202, 0.108), "strip");
  pair("shank", "shank", "hull", 1.5, box(-0.058, 0.044, 0.055, 0.132, 0.02));
  pair("thigh", "thigh", "hull", 2, box(-0.094, 0.008, 0.093, 0.172, 0.03));
  pair("skirt", "thigh", "holo", 2.2, box(0.07, 0.004, 0.105, 0.166), "pane");
  s.plate("pelvis", "pelvis", "hull-deep", 3.5, sides([[0.095, 0.1], [0.06, 0.156], [-0.085, 0.156], [-0.113, 0.115]]))
    .strip("lumbar", "tie", "magenta", 3.7, sides([[0.1, 0.09], [0.062, 0.128], [-0.08, 0.128], [-0.118, 0.09]]))
    .plate("torso", "chest", "hull-lift", 4, sides([[0.116, 0.095], [0.084, 0.14], [-0.1, 0.14], [-0.129, 0.11]]))
    .pane("torso", "bib", "holo", 4.1, box(0.104, -0.118, 0.13, 0.118), null)
    .strip("torso", "spine-light", "cyan", 4.4, box(-0.135, -0.03, -0.112, 0.03))
    .plate("neck", "neck", "hull-deep", 4.6, box(-0.052, -0.045, 0.062, 0.045, 0.02))
    .plate("head", "helmet", "hull-lift", 6, HELMET_PLAN)
    .strip("head", "visor", "cyan", 6.2, VISOR_PLAN);
  if (fine) s.seam("head", "helmet-seam", "cyan", 6.1, [[-0.083, 0], [0.106, 0]]);

  for (const [side, w] of SIDES) {
    const far = side === "l";
    const z = [far ? 1 : 6, 4, 2.4] as const, zp = [far ? 1.3 : 6.3, 4.3, 5] as const;
    const span = (p: number, q: number): [number, number] => (w > 0 ? [p, q] : [-q, -p]);
    s.lathe(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", [z[0] - 0.2, 3.8, 2.2], [[-0.03, 0.032], [0.032, 0.032]], { far });
    if (!fine) {
      s.lathe(`arm-${side}`, `arm-${side}`, "hull", [z[0], 4, 5], [[-0.032, 0.032], [-0.006, 0.058], [0.05, 0.058], [0.076, 0.046], [0.3, 0.04]], { far })
        .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", [z[0] + 0.1, 4.1, 2.5], [[0.016, 0.046], [0.215, 0.038]], { far })
        .lathe(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", [z[0] + 0.2, 4.2, 2.6], [[0.09, 0.0495], [0.12, 0.0495]])
        .prism(`hand-${side}`, `hand-${side}`, "hull-deep", [z[0] + 0.15, 4.15, 2.55], [[-0.01, -0.033], [-0.01, 0.033], [0.06, 0.038], [0.14, 0.03], [0.165, 0.01], [0.165, -0.012], [0.14, -0.032], [0.066, -0.036]], ...span(-0.018, 0.015), skin);
      continue;
    }
    s.lathe(`arm-${side}`, `arm-${side}`, "hull", z, [[0.066, 0.048], [0.285, 0.043], [0.3, 0.028]], { far })
      .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", [z[0] + 0.1, 4.1, 2.5], [[0.016, 0.042], [0.08, 0.048], [0.215, 0.038], [0.23, 0.028]], { far })
      .lathe(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", [z[0] + 0.2, 4.2, 2.6], [[0.096, 0.0495], [0.12, 0.0485]])
      .lathe(`arm-${side}`, `pauldron-${side}`, "hull-lift", zp, [[-0.032, 0.032], [-0.006, 0.058], [0.05, 0.058], [0.076, 0.032]], { far })
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", [z[0] + 0.15, 4.15, 2.55], [[-0.01, -0.033], [-0.01, 0.033], [0.055, 0.037], [0.094, 0.034], [0.094, -0.03], [0.066, -0.036]], ...span(-0.018, 0.015), skin)
      .prism(`thumb-metacarpal-${side}`, `thumb-${side}`, "hull", [z[0] + 0.12, 4.12, 2.52], [[0, -0.01], [0, 0.01], [0.09, 0.008], [0.09, -0.007]], ...span(-0.007, 0.013), { ...skin, far })
      .prism(`middle-proximal-${side}`, `fingers-${side}`, "hull", [z[0] + 0.13, 4.13, 2.53], [[-0.006, -0.04], [-0.006, 0.005], [0.04, 0.006], [0.04, -0.038]], ...span(-0.01, 0.015), { ...skin, far })
        .prism(`middle-middle-${side}`, `fingertips-${side}`, "hull", [z[0] + 0.125, 4.125, 2.525], [[0, -0.036], [0, 0.006], [0.03, 0.005], [0.044, -0.003], [0.033, -0.027], [0.012, -0.036]], ...span(-0.01, 0.015), { ...skin, far })
        .prism(`index-proximal-${side}`, `index-${side}`, "hull", [z[0] + 0.14, 4.14, 2.54], [[-0.002, -0.01], [-0.002, 0.01], [0.037, 0.009], [0.037, -0.009]], ...span(-0.007, 0.013), { ...skin, far })
        .prism(`index-middle-${side}`, `index-tip-${side}`, "hull", [z[0] + 0.135, 4.135, 2.535], [[0, -0.009], [0, 0.009], [0.032, 0.007], [0.042, 0], [0.032, -0.006]], ...span(-0.007, 0.013), { ...skin, far });
  }
  if (fine)
    s.lathe("hair-bun", "top-knot", "hull", [3.9, 5.9, 6.4], [[0, 0.022], [0.012, 0.034], [0.04, 0.034], [0.05, 0.024]], head)
      .lathe("hair-bun", "top-knot-light", "magenta", [3.95, 5.95, 6.45], [[0.05, 0.014], [0.06, 0.014]], head)
      .lathe("cup", "cup", "hull-lift", [1.6, 7, 8], [[0, 0.024], [0.006, 0.03], [0.05, 0.045], [0.065, 0.046]], china)
      .lathe("cup", "cup-rim", "cyan", [1.65, 7.05, 8.05], [[0.057, 0.0475], [0.065, 0.0475]], china)
      .lathe("milk-jug", "jug", "visor", [6.6, 7, 8], [[0, 0.041], [0.008, 0.0445], [0.085, 0.038], [0.108, 0.035], [0.115, 0.0365]], { ...steel, role: "body" })
      .lathe("milk-jug", "jug-band", "cyan", [6.7, 7.1, 8.1], [[0.04, 0.0455], [0.052, 0.0445]], steel);
  else
    s.lathe("hair-bun", "top-knot", "hull", [3.9, 5.9, 6.4], [[0, 0.024], [0.02, 0.034], [0.058, 0.014]], head)
      .lathe("cup", "cup", "hull-lift", [1.6, 7, 8], [[0, 0.024], [0.05, 0.045], [0.065, 0.046]], china)
      .lathe("milk-jug", "jug", "visor", [6.6, 7, 8], [[0, 0.043], [0.085, 0.038], [0.115, 0.036]], { ...steel, role: "body" });
  s.lathe("cup", "crema", "glow", [1.7, 7.1, 8.1], fine ? [[0.062, 0.038], [0.067, 0.038]] : [[0.058, 0.038], [0.07, 0.038]], china)
    .lathe("cup", "steam", "holo", [1.8, 7.2, 8.2], fine ? [[0.09, 0], [0.105, 0.015], [0.126, 0]] : [[0.1, 0], [0.118, 0.018], [0.14, 0]], { ...china, role: "body" })
    .prism("cup", "cup-handle", "hull-lift", [1.55, 6.9, 7.9], [[0.014, 0.034], [0.014, 0.062], [0.05, 0.062], [0.056, 0.046], [0.046, 0.046], [0.044, 0.052], [0.024, 0.052], [0.024, 0.036]], -0.005, 0.005, china)
    .prism("milk-jug", "jug-spout", "visor", [6.65, 7.05, 8.05], [[0.088, 0.03], [0.106, 0.033], [0.12, 0.04], [0.126, 0.053], [0.1, 0.043], [0.088, 0.037]], -0.014, 0.014, { ...steel, role: "body" })
    .prism("milk-jug", "jug-handle", "hull-deep", [6.55, 6.95, 7.95], [[0.02, -0.034], [0.02, -0.068], [0.03, -0.078], [0.09, -0.078], [0.1, -0.068], [0.1, -0.034], [0.09, -0.034], [0.09, -0.063], [0.085, -0.068], [0.035, -0.068], [0.03, -0.063], [0.03, -0.034]], -0.006, 0.006, steel);

  for (const [side, w] of SIDES) {
    s.strut(`thigh-${side}`, `thigh-${side}`, "hull", [0.002, 0.925, w * 0.09], [-0.001, 0.518, w * 0.086], box(-0.091, -0.082, 0.091, 0.082, 0.03), { ...leg, taper: [1, 0.6] })
      .side(`shank-${side}`, `knee-joint-${side}`, "hull-deep", octagon(-0.002, 0.492, 0.04), w * 0.044, w * 0.128, leg)
      .side(`shank-${side}`, `shank-${side}`, "hull", SHANK, w * 0.044, w * 0.132, leg)
      .side(`foot-${side}`, `boot-${side}`, "hull-deep", fine ? [[-0.064, 0.012], [0.155, 0.012], [0.155, 0.04], [0.068, 0.098], [-0.05, 0.098], [-0.064, 0.083]] : [[-0.064, 0], [0.155, 0], [0.155, 0.04], [0.068, 0.098], [-0.05, 0.098], [-0.064, 0.083]], w * 0.036, w * 0.137, shoe)
      .side(`toe-${side}`, `toe-${side}`, "hull-deep", fine ? [[0.145, 0.012], [0.203, 0.012], [0.214, 0.02], [0.214, 0.03], [0.145, 0.042]] : [[0.145, 0], [0.2, 0], [0.214, 0.014], [0.214, 0.03], [0.145, 0.042]], w * 0.044, w * 0.13, shoe)
      .side(`thigh-${side}`, `skirt-${side}`, "holo", [[0.07, 0.925], [0.105, 0.925], [0.105, 0.505], [0.085, 0.505]], w * 0.004, w * 0.166, { role: "body" });
    if (fine)
      s.side(`shank-${side}`, `knee-${side}`, "hull-lift", KNEE, w * 0.052, w * 0.122, leg)
        .block(`shank-${side}`, `shank-light-${side}`, "cyan", [-0.021, 0.16, w * 0.128], [0, 0.395, w * 0.136], leg)
        .side(`shank-${side}`, `shin-light-${side}`, "cyan", [[0.05, 0.395], [0.059, 0.395], [0.046, 0.16], [0.037, 0.16]], w * 0.076, w * 0.096, leg)
        .block(`foot-${side}`, `sole-${side}`, "magenta", [-0.066, 0, w * 0.034], [0.15, 0.018, w * 0.14], shoe)
        .block(`toe-${side}`, `toe-sole-${side}`, "magenta", [0.146, 0, w * 0.042], [0.208, 0.016, w * 0.133], shoe)
        .side("head", `comm-${side}`, "magenta", octagon(-0.01, 1.61, 0.02), w * 0.07, w * 0.087, head);
  }
  s.fore("pelvis", "pelvis", "hull-deep", both([[0.062, 0.83], [0.15, 0.895], [0.156, 0.995]]), -0.113, 0.095, leg)
    .fore("pelvis", "skirt-top", "holo", both([[0.166, 0.93], [0.15, 1.072]]), 0.09, 0.105, { role: "body" })
    .block("lumbar", "waist-core", "hull-deep", [-0.092, 0.985, -0.1], [0.07, 1.19, 0.1]);
  if (fine) s.top("lumbar", "abdomen-0", "hull", box(-0.114, -0.126, 0.09, 0.126, 0.04), 1.003, 1.075).top("lumbar", "abdomen-1", "hull", box(-0.121, -0.123, 0.1, 0.123, 0.04), 1.09, 1.162);
  else s.top("lumbar", "abdomen", "hull", box(-0.118, -0.124, 0.095, 0.124, 0.04), 1.003, 1.162);
  s.top("lumbar", "tie", "magenta", box(-0.122, -0.13, 0.108, 0.13, 0.04), fine ? 1.076 : 1.068, fine ? 1.089 : 1.096)
    .fore("torso", "chest", "hull-lift", CHEST_FRONT, fine ? -0.11 : -0.127, fine ? 0.092 : 0.114);
  if (fine) s.fore("torso", "chest-plate", "hull-lift", both([[0.1, 1.19], [0.126, 1.25], [0.126, 1.38], [0.1, 1.435], [0.05, 1.452]]), 0.088, 0.116).fore("torso", "pack", "hull", box(-0.09, 1.24, 0.09, 1.42, 0.03), -0.129, -0.105);
  s.block("torso", "spine-light", "cyan", [-0.135, 1.26, -0.03], [-0.125, 1.38, 0.03])
    .fore("torso", "bib", "holo", BIB_FRONT, 0.104, 0.13, { role: "body" })
    .side("neck", "neck", "hull-deep", NECK, -0.045, 0.045, head)
    .side("head", "helmet", "hull-lift", HELMET, -0.046, 0.046, head)
    .side("head", "helmet-cheek-l", "hull-lift", HELMET, 0.046, 0.08, { ...head, taper: [1, 0.62] })
    .side("head", "helmet-cheek-r", "hull-lift", HELMET, -0.08, -0.046, { ...head, taper: [0.62, 1] })
    .top("head", "visor", "cyan", VISOR_WRAP, 1.6, 1.662, skin);
  if (fine) s.side("head", "helmet-crest", "cyan", [[-0.035, 1.724], [0.071, 1.724], [0.067, 1.732], [-0.033, 1.732]], -0.006, 0.006, head);
}

/** 🧍️ The figure at 1:200 (module level): one module per rigid group in two navy steps, the helmet the one raised part; visor, waist band and the apron panes are the lights. */
function small(s: Sheet): void {
  const BOOT2: V[] = [[-0.064, 0], [0.19, 0], [0.214, 0.024], [0.214, 0.04], [0.068, 0.098], [-0.064, 0.098]];
  const SHANK2: V[] = [[-0.06, 0.51], [0.058, 0.51], [0.04, 0.095], [-0.05, 0.095], [-0.079, 0.355]];
  const TRUNK: V[] = [[-0.115, 1.003], [0.09, 1.003], [0.116, 1.23], [0.116, 1.41], [0.076, 1.45], [0.03, 1.45], [0.05, 1.52], [-0.03, 1.52], [-0.05, 1.468], [-0.089, 1.468], [-0.129, 1.428], [-0.129, 1.25]];
  const TRUNK_FRONT: V[] = both([[0.126, 1.003], [0.118, 1.085], [0.14, 1.25], [0.14, 1.41], [0.1, 1.45], [0.045, 1.45], [0.045, 1.52]]);
  const HEAD_FRONT: V[] = both([[0.04, 1.508], [0.08, 1.548], [0.08, 1.689], [0.04, 1.729]]);
  const SKIRT: V[] = [[0.06, 0.925], [0.105, 0.925], [0.105, 0.505], [0.07, 0.505]];
  s.on("elevation");
  for (const [side, far] of [["l", true], ["r", false]] as const) {
    const z = far ? 2 : 5;
    s.plate(`thigh-${side}`, `thigh-${side}`, far ? "hull-deep" : "hull", z, [[-0.088, 0.925], [0.097, 0.925], [0.06, 0.525], [-0.06, 0.525], [-0.094, 0.875]])
      .plate(`shank-${side}`, `shank-${side}`, far ? "hull-deep" : "hull", z + 0.1, SHANK2)
      .plate(`foot-${side}`, `boot-${side}`, "hull-deep", z + 0.4, BOOT2)
      .pane(`thigh-${side}`, `skirt-${side}`, "holo", z + 0.6, SKIRT, null);
  }
  s.plate("pelvis", "pelvis", "hull-deep", 3, box(-0.113, 0.845, 0.095, 0.995, 0.04))
    .plate("torso", "trunk", "hull", 3.5, TRUNK)
    .pane("torso", "bib", "holo", 3.8, [[0.085, 1.1], [0.13, 1.1], [0.13, 1.4], [0.1, 1.4]], null)
    .strip("torso", "tie", "magenta", 3.9, box(-0.126, 1.06, 0.13, 1.1))
    .plate("head", "helmet", "hull-lift", 4, [[-0.043, 1.508], [0.1, 1.508], [0.14, 1.548], [0.14, 1.689], [0.1, 1.729], [-0.043, 1.729], [-0.083, 1.689], [-0.083, 1.548]])
    .strip("head", "visor", "cyan", 4.2, [[0.04, 1.59], [0.14, 1.59], [0.14, 1.67], [0.04, 1.67]]);
  s.on("front");
  for (const [side, w] of SIDES) {
    const m = (p: readonly V[]) => (w > 0 ? [...p] : mirror(p));
    s.plate(`thigh-${side}`, `thigh-${side}`, "hull", 2, m([[0.012, 0.925], [0.174, 0.925], [0.135, 0.525], [0.036, 0.525]]))
      .plate(`shank-${side}`, `shank-${side}`, "hull", 2.1, m([[0.036, 0.51], [0.136, 0.51], [0.118, 0.095], [0.054, 0.095]]))
      .plate(`foot-${side}`, `boot-${side}`, "hull-deep", 2.4, m(box(0.036, 0, 0.137, 0.098, [0, 0, 0.04, 0])))
      .pane(`thigh-${side}`, `skirt-${side}`, "holo", 2.8, m([[0.004, 0.925], [0.166, 0.925], [0.166, 0.505], [0.004, 0.505]]), null);
  }
  s.plate("pelvis", "pelvis", "hull-deep", 1, both([[0.062, 0.83], [0.15, 0.895], [0.156, 0.995]]))
    .plate("torso", "trunk", "hull", 3.5, TRUNK_FRONT)
    .pane("torso", "bib", "holo", 3.8, both([[0.118, 1.1], [0.118, 1.352], [0.07, 1.4]]), null)
    .strip("torso", "tie", "magenta", 3.9, box(-0.13, 1.06, 0.13, 1.1))
    .plate("head", "helmet", "hull-lift", 6, HEAD_FRONT)
    .strip("head", "visor", "cyan", 6.2, box(-0.08, 1.59, 0.08, 1.67));
  s.on("plan");
  for (const [side, w] of SIDES) {
    const m = (p: readonly V[]) => (w > 0 ? [...p] : flip(p));
    s.plate(`foot-${side}`, `boot-${side}`, "hull-deep", 1, m(box(-0.064, 0.036, 0.214, 0.137, [0, 0.04, 0.04, 0])))
      .plate(`shank-${side}`, `shank-${side}`, "hull", 1.5, m(box(-0.079, 0.04, 0.058, 0.134, 0.04)))
      .plate(`thigh-${side}`, `thigh-${side}`, "hull", 2, m(box(-0.094, 0.008, 0.093, 0.172, 0.04)))
      .pane(`thigh-${side}`, `skirt-${side}`, "holo", 2.2, m(box(0.06, 0.004, 0.105, 0.166)), null);
  }
  s.plate("pelvis", "pelvis", "hull-deep", 3.5, sides([[0.095, 0.1], [0.04, 0.156], [-0.07, 0.156], [-0.113, 0.113]]))
    .plate("torso", "trunk", "hull", 4, sides([[0.116, 0.1], [0.076, 0.14], [-0.089, 0.14], [-0.129, 0.1]]))
    .strip("torso", "tie", "magenta", 3.9, sides([[0.13, 0.09], [0.09, 0.13], [-0.086, 0.13], [-0.126, 0.09]]))
    .pane("torso", "bib", "holo", 4.1, box(0.085, -0.118, 0.13, 0.118), null)
    .plate("head", "helmet", "hull-lift", 6, box(-0.083, -0.08, 0.14, 0.08, 0.04))
    .strip("head", "visor", "cyan", 6.2, [[0.14, -0.04], [0.14, 0.04], [0.1, 0.08], [0.07, 0.08], [0.07, -0.08], [0.1, -0.08]]);
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const z = far ? 1 : 6;
    s.lathe(`arm-${side}`, `arm-${side}`, "hull", [z, 4, 5], [[-0.02, 0.058], [0.07, 0.058], [0.3, 0.04]], { far })
      .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull", [z + 0.1, 4.1, 2.5], [[0, 0.046], [0.24, 0.036]], { far })
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", [z + 0.15, 4.15, 2.55], [[-0.012, -0.034], [-0.012, 0.034], [0.13, 0.036], [0.165, 0.001], [0.13, -0.034]], w > 0 ? -0.03 : -0.03, 0.03, skin);
    s.strut(`thigh-${side}`, `thigh-${side}`, "hull", [0.002, 0.925, w * 0.09], [0, 0.525, w * 0.086], box(-0.091, -0.082, 0.091, 0.082, 0.04), { ...leg, taper: [1, 0.64] })
      .side(`shank-${side}`, `shank-${side}`, "hull", SHANK2, w * 0.04, w * 0.134, leg)
      .side(`foot-${side}`, `boot-${side}`, "hull-deep", BOOT2, w * 0.036, w * 0.137, shoe)
      .side(`thigh-${side}`, `skirt-${side}`, "holo", SKIRT, w * 0.004, w * 0.166, { role: "body" });
  }
  s.lathe("hair-bun", "top-knot", "hull-deep", [3.9, 5.9, 6.4], [[0, 0.036], [0.06, 0.02]], head)
    .lathe("cup", "cup", "hull", [1.6, 7, 8], [[0, 0.03], [0.065, 0.046]], china)
    .lathe("cup", "steam", "holo", [1.8, 7.2, 8.2], [[0.125, 0], [0.15, 0.026], [0.185, 0]], { ...china, role: "body" })
    .lathe("milk-jug", "jug", "visor", [6.6, 7, 8], [[0, 0.044], [0.115, 0.037]], { ...steel, role: "body" });
  s.fore("pelvis", "pelvis", "hull-deep", both([[0.062, 0.83], [0.15, 0.895], [0.156, 0.995]]), -0.113, 0.095, leg)
    .fore("torso", "trunk", "hull", TRUNK_FRONT, -0.129, 0.116)
    .fore("torso", "bib", "holo", both([[0.118, 1.1], [0.118, 1.352], [0.07, 1.4]]), 0.085, 0.13, { role: "body" })
    .top("torso", "tie", "magenta", sides([[0.13, 0.09], [0.09, 0.13], [-0.086, 0.13], [-0.126, 0.09]]), 1.06, 1.1)
    .fore("head", "helmet", "hull-lift", HEAD_FRONT, -0.083, 0.14, head)
    .top("head", "visor", "cyan", [[0.145, -0.085], [0.145, 0.085], [0.07, 0.085], [0.07, -0.085]], 1.59, 1.67, skin);
}

/** 🧍️ The figure at 1:500 (glyph level): a helmet octagon with a cyan visor band over a V trunk wedge, two plates per leg and arm, the apron as one teal front. */
function tiny(s: Sheet): void {
  const TRUNK: V[] = [[-0.137, 1.0], [0.1, 1.0], [0.13, 1.2], [0.13, 1.38], [0.03, 1.5], [-0.04, 1.5], [-0.137, 1.41]];
  const HELM: V[] = [[-0.003, 1.508], [0.06, 1.508], [0.14, 1.588], [0.14, 1.649], [0.06, 1.729], [-0.003, 1.729], [-0.083, 1.649], [-0.083, 1.588]];
  const HIP_FRONT: V[] = both([[0.1, 0.85], [0.156, 0.906], [0.156, 1.0]]);
  const APRON_FRONT: V[] = both([[0.15, 0.51], [0.15, 1.08], [0.118, 1.1], [0.118, 1.3], [0.018, 1.4]]);
  const LEG: V[] = [[-0.09, 0.93], [0.1, 0.93], [0.062, 0.52], [-0.062, 0.52]];
  const SHIN: V[] = [[-0.064, 0.51], [0.058, 0.51], [0.045, 0.09], [-0.06, 0.09]];
  const SHOE: V[] = [[-0.064, 0], [0.19, 0], [0.214, 0.024], [0.07, 0.1], [-0.064, 0.1]];
  s.on("elevation");
  for (const side of ["l", "r"] as const) s.plate(`thigh-${side}`, `thigh-${side}`, "hull", side === "l" ? 2 : 5, LEG).plate(`shank-${side}`, `shank-${side}`, "hull-deep", side === "l" ? 2.1 : 5.1, SHIN).plate(`foot-${side}`, `boot-${side}`, "hull-deep", side === "l" ? 2.2 : 5.2, SHOE);
  s.plate("pelvis", "pelvis", "hull-deep", 3, box(-0.113, 0.85, 0.095, 1.0, 0.03))
    .pane("pelvis", "apron", "holo", 5.6, box(0.06, 0.51, 0.13, 1.4), null)
;
  s.on("front");
  for (const [side, w] of SIDES) {
    const m = (p: readonly V[]) => (w > 0 ? [...p] : mirror(p));
    s.plate(`thigh-${side}`, `thigh-${side}`, "hull", 2, m([[0.01, 0.93], [0.172, 0.93], [0.135, 0.52], [0.036, 0.52]])).plate(`shank-${side}`, `shank-${side}`, "hull-deep", 2.1, m([[0.036, 0.51], [0.136, 0.51], [0.12, 0.09], [0.052, 0.09]])).plate(`foot-${side}`, `boot-${side}`, "hull-deep", 2.4, m(box(0.036, 0, 0.137, 0.1, [0, 0, 0.03, 0])));
  }
  s.plate("pelvis", "pelvis", "hull-deep", 1, HIP_FRONT)
    .pane("pelvis", "apron", "holo", 3.8, APRON_FRONT, null);
  s.on("plan");
  for (const [side, w] of SIDES) {
    const m = (p: readonly V[]) => (w > 0 ? [...p] : flip(p));
    s.plate(`foot-${side}`, `boot-${side}`, "hull-deep", 1, m(box(-0.064, 0.036, 0.214, 0.137, [0, 0.03, 0.03, 0]))).plate(`shank-${side}`, `shank-${side}`, "hull-deep", 1.5, m(box(-0.064, 0.04, 0.058, 0.134, 0.02))).plate(`thigh-${side}`, `thigh-${side}`, "hull", 2, m(box(-0.09, 0.008, 0.1, 0.172, 0.03)));
  }
  s.plate("pelvis", "pelvis", "hull-deep", 3.5, box(-0.113, -0.156, 0.095, 0.156, 0.04))
    .pane("pelvis", "apron", "holo", 4.1, box(0.06, -0.15, 0.13, 0.15), null);
  s.slab("torso", "trunk", "hull", [3.5, 3.5, 4], TRUNK, -0.14, 0.14)
    .slab("head", "helmet", "hull", [4, 6, 6], HELM, -0.08, 0.08, head)
    .slab("head", "visor", "cyan", [4.2, 6.2, 6.2], box(0.03, 1.588, 0.143, 1.668), -0.083, 0.083, skin);
  for (const [side, w] of SIDES) {
    s.lathe(`arm-${side}`, `arm-${side}`, "hull-deep", [side === "l" ? 1 : 6, 4, 5], [[-0.03, 0.058], [0.3, 0.045]])
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", [side === "l" ? 1.1 : 6.1, 4.1, 2.5], [[0, 0.046], [0.4, 0.036]]);
    s.strut(`thigh-${side}`, `thigh-${side}`, "hull", [0.005, 0.93, w * 0.091], [0, 0.52, w * 0.0855], box(-0.095, -0.081, 0.095, 0.081, 0.03), { ...leg, taper: [1, 0.64] })
      .side(`shank-${side}`, `shank-${side}`, "hull-deep", SHIN, w * 0.036, w * 0.136, leg)
      .side(`foot-${side}`, `boot-${side}`, "hull-deep", SHOE, w * 0.036, w * 0.137, shoe);
  }
  s.fore("pelvis", "pelvis", "hull-deep", HIP_FRONT, -0.113, 0.095, leg)
    .fore("pelvis", "apron", "holo", APRON_FRONT, 0.06, 0.13, { weights: [{ bone: "pelvis", weight: 0.5 }, { bone: "torso", weight: 0.5 }] })
;
}

const fifty = a.sheet(50);
detailed(fifty, 50);
fifty.decide(
  {
    essence: { en: "A barista in a slim plated exo-suit: navy plates with open joints, pauldrons, gauntlets with a cyan light band, greaves with a cyan light line and magenta soles; over it a projected hologram apron (scan-lined bib on cyan halter lines, skirt panes over the thighs) tied with a magenta light band; a helmet whose face is one cyan visor with a top-knot module in place of the bun; a faceted cup with a cyan rim whose crema glows white under a hovering steam shard, and a teal steel jug with spout, handle and light band.", de: "Eine Barista im schlanken Platten-Exoanzug: marineblaue Platten mit offenen Gelenken, Schulterstücke, Stulpen mit cyanfarbenem Lichtband, Beinschienen mit cyanfarbener Lichtlinie und magentafarbene Sohlen; darüber eine projizierte Hologrammschürze (Latz mit Abtastzeilen an cyanfarbenen Nackenlinien, Schürzenbahnen über den Oberschenkeln), gebunden mit einem magentafarbenen Lichtband; ein Helm, dessen Gesicht ein cyanfarbenes Visier ist, mit einem Knotenmodul anstelle des Haarknotens; eine facettierte Tasse mit cyanfarbenem Rand, deren Crema weiß glüht, darüber eine schwebende Dampfscherbe, und ein petrolfarbenes Stahlkännchen mit Ausguss, Henkel und Lichtband." },
    proportions: { en: "Stature 1.73 m, 0.42 m over the pauldrons; hip, knee, ankle, shoulder, elbow and wrist are the measured joints, so every pose moves on the same pivots; every edge straight, every corner a 45° chamfer; cup and jug keep their measured length and radius.", de: "Körperhöhe 1,73 m, 0,42 m über die Schulterstücke; Hüfte, Knie, Knöchel, Schulter, Ellbogen und Handgelenk sind die gemessenen Gelenke, sodass jede Pose um dieselben Drehpunkte bewegt; jede Kante gerade, jede Ecke eine 45°-Fase; Tasse und Kännchen behalten ihre gemessene Länge und ihren Radius." },
    simplified: { en: "Face, hair and ears are a helmet with visor, the bun a turned module; top, apron and jeans are suit plates and hologram panes; each hand is a palm, a thumb, a two-part index and a two-part block for the other fingers; arms, hands, cup and jug are solids on their bones so they read in every view and pose.", de: "Gesicht, Haar und Ohren sind ein Helm mit Visier, der Knoten ein gedrehtes Modul; Oberteil, Schürze und Jeans sind Anzugplatten und Hologrammscheiben; jede Hand ist Handfläche, Daumen, zweiteiliger Zeigefinger und ein zweiteiliger Block für die übrigen Finger; Arme, Hände, Tasse und Kännchen sind Körper auf ihren Knochen, damit sie in jeder Ansicht und Pose stimmen." },
    omitted: { en: "Facial features, apron pocket and strap buckle, drawstrings, distal finger joints, ring and little finger as parts of their own, laces.", de: "Gesichtszüge, Schürzentasche und Bandschnalle, Kordeln, Fingerendglieder, Ring- und Kleinfinger als eigene Teile, Schnürsenkel." },
  },
  {
    essence: { en: "The same figure as a body: octagonal arm shells and pauldrons, gauntlets with a cyan ring, tapered thigh shells, shin plates with light strips, boots on magenta soles, two abdomen rings around a dark core, a chest shell with breast plate and back module, a magenta waist band standing proud, the apron as thin teal plates in front of chest, hips and thighs, a helmet chamfered in three views with a wrap-around visor and crest, the top-knot module, the faceted cup with glowing crema and its steam crystal hovering clear, the octagonal jug with spout and handle.", de: "Dieselbe Figur als Körper: achteckige Armschalen und Schulterstücke, Stulpen mit cyanfarbenem Ring, verjüngte Oberschenkelschalen, Schienbeinplatten mit Lichtstreifen, Stiefel auf magentafarbenen Sohlen, zwei Bauchringe um einen dunklen Kern, eine Brustschale mit Brustplatte und Rückenmodul, ein vorstehendes magentafarbenes Taillenband, die Schürze als dünne petrolfarbene Platten vor Brust, Hüfte und Oberschenkeln, ein in drei Ansichten gefaster Helm mit umlaufendem Visier und Kamm, das Knotenmodul, die facettierte Tasse mit glühender Crema und frei schwebendem Dampfkristall, das achteckige Kännchen mit Ausguss und Henkel." },
    proportions: { en: "Height 1.73 m, width 0.42 m, depth 0.34 m at rest; limbs are octagonal prisms of the drawn flat-to-flat width with straight tapers.", de: "Höhe 1,73 m, Breite 0,42 m, Tiefe 0,34 m in Ruhe; die Glieder sind achteckige Prismen der gezeichneten Schlüsselweite mit gerader Verjüngung." },
    simplified: { en: "One rigid shell per bone with an open joint between; round parts are octagons; the apron plates ride on torso, pelvis and thighs.", de: "Eine starre Schale je Knochen mit offenem Gelenk dazwischen; runde Teile sind Achtecke; die Schürzenplatten sitzen auf Brustkorb, Becken und Oberschenkeln." },
    omitted: { en: "Halter lines and helmet seam (lines without volume), scan lines, facial features, distal finger joints.", de: "Nackenlinien und Helmfuge (Linien ohne Volumen), Abtastzeilen, Gesichtszüge, Fingerendglieder." },
  },
);
const hundred = a.sheet(100);
detailed(hundred, 100);
hundred.decide(
  {
    essence: { en: "The plated barista with fewer, larger plates: suit plates with open elbow and knee joints, pauldrons, gauntlets with the cyan band, the hologram apron with its magenta waist band, the visor helmet with top-knot, cup with glowing crema and steam shard, teal jug with spout and handle.", de: "Die Platten-Barista mit weniger, größeren Platten: Anzugplatten mit offenen Ellbogen- und Kniegelenken, Schulterstücke, Stulpen mit cyanfarbenem Band, die Hologrammschürze mit magentafarbenem Taillenband, der Visierhelm mit Knotenmodul, Tasse mit glühender Crema und Dampfscherbe, petrolfarbenes Kännchen mit Ausguss und Henkel." },
    proportions: { en: "Same joints and extents as 1:50; the waist band is twice as tall (28 mm) so it still prints.", de: "Dieselben Gelenke und Ausmaße wie 1:50; das Taillenband ist doppelt so hoch (28 mm), damit es noch druckt." },
    simplified: { en: "The two abdomen rings are one plate, the knee cap is part of the shin plate, the fingers are one mitt block beside palm and thumb, the top-knot has no light of its own.", de: "Die zwei Bauchringe sind eine Platte, die Kniekappe gehört zur Schienbeinplatte, die Finger sind ein Fäustlingsblock neben Handfläche und Daumen, das Knotenmodul hat kein eigenes Licht." },
    omitted: { en: "Helmet seam, comm node, halter lines, scan lines, shin light lines, magenta soles, cup rim light and jug light band.", de: "Helmfuge, Funkknoten, Nackenlinien, Abtastzeilen, Schienbein-Lichtlinien, magentafarbene Sohlen, Tassenrandlicht und Kännchen-Lichtband." },
  },
  {
    essence: { en: "The 1:100 body: one shell per segment, one abdomen ring, mitt hands, the apron plates, the proud magenta waist band, the helmet with wrap-around visor, top-knot, cup with crema and steam crystal, jug with spout and handle.", de: "Der 1:100-Körper: eine Schale je Segment, ein Bauchring, Fäustlingshände, die Schürzenplatten, das vorstehende magentafarbene Taillenband, der Helm mit umlaufendem Visier, Knotenmodul, Tasse mit Crema und Dampfkristall, Kännchen mit Ausguss und Henkel." },
    proportions: { en: "Extents of the 1:50 body; boots stand on the ground without a separate sole.", de: "Ausmaße des 1:50-Körpers; die Stiefel stehen ohne eigene Sohle auf dem Boden." },
    simplified: { en: "Fingers merged into one block, abdomen rings merged, knee caps merged into the shin plates.", de: "Finger zu einem Block, Bauchringe und Kniekappen in die Nachbarplatten zusammengefasst." },
    omitted: { en: "Light strips of the shins, soles, comm nodes, helmet crest, rim and band lights.", de: "Lichtstreifen der Schienbeine, Sohlen, Funkknoten, Helmkamm, Rand- und Bandlichter." },
  },
);
const twoHundred = a.sheet(200);
small(twoHundred);
twoHundred.decide(
  {
    essence: { en: "A plated figure in few plates: thigh, shin and boot per leg, pelvis, one trunk shell, arm with pauldron, gauntlet and mitt hand per side, the helmet with a tall cyan visor and a top-knot; the apron is a teal bib and two skirt panes under a magenta waist band; cup with glowing crema under its steam shard, teal jug.", de: "Eine Plattenfigur aus wenigen Platten: Oberschenkel, Schienbein und Stiefel je Bein, Becken, eine Rumpfschale, Arm mit Schulterstück, Stulpe und Fäustlingshand je Seite, der Helm mit hohem cyanfarbenem Visier und Knotenmodul; die Schürze ist ein petrolfarbener Latz und zwei Schürzenbahnen unter einem magentafarbenen Taillenband; Tasse mit glühender Crema unter ihrer Dampfscherbe, petrolfarbenes Kännchen." },
    proportions: { en: "Measured joints and extents; lights are enlarged to print: visor 75 mm tall, waist band 40 mm, apron panes 45 mm deep in the side view.", de: "Gemessene Gelenke und Ausmaße; Lichter sind druckbar vergrößert: Visier 75 mm hoch, Taillenband 40 mm, Schürzenscheiben in der Seitenansicht 45 mm tief." },
    simplified: { en: "Lumbar and chest are one shell, knee joint and toe cap merge into shin and boot, pauldron and upper arm are one turned part, the hand is one mitt, cup and jug are plain tapered octagons.", de: "Lende und Brust sind eine Schale, Kniegelenk und Zehenkappe gehen in Schienbein und Stiefel auf, Schulterstück und Oberarm sind ein Drehteil, die Hand ist ein Fäustling, Tasse und Kännchen sind schlichte verjüngte Achtecke." },
    omitted: { en: "Open joints, gauntlet band, spine light, fingers and thumb, handles and spout, all seams.", de: "Offene Gelenke, Stulpenband, Rückenlicht, Finger und Daumen, Henkel und Ausguss, alle Fugen." },
  },
  {
    essence: { en: "The 1:200 body: tapered thigh shells, shin plates and boots, pelvis, one trunk shell with back module, the apron plates and the proud waist band, octagonal arms and gauntlets, mitt hands, the faceted helmet with visor band, top-knot, cup with crema and steam crystal, jug.", de: "Der 1:200-Körper: verjüngte Oberschenkelschalen, Schienbeinplatten und Stiefel, Becken, eine Rumpfschale mit Rückenmodul, die Schürzenplatten und das vorstehende Taillenband, achteckige Arme und Stulpen, Fäustlingshände, der facettierte Helm mit Visierband, Knotenmodul, Tasse mit Crema und Dampfkristall, Kännchen." },
    proportions: { en: "Extents of the measured body at rest; one solid per bone the drawing shows.", de: "Ausmaße des gemessenen Körpers in Ruhe; ein Körper je gezeichnetem Knochen." },
    simplified: { en: "Trunk in one shell on the chest bone, boot and toe in one wedge on the foot.", de: "Rumpf in einer Schale auf dem Brustknochen, Stiefel und Zehe in einem Keil auf dem Fuß." },
    omitted: { en: "Joints, fingers, handles, spout, small lights.", de: "Gelenke, Finger, Henkel, Ausguss, kleine Lichter." },
  },
);
const fiveHundred = a.sheet(500);
tiny(fiveHundred);
fiveHundred.decide(
  {
    essence: { en: "A 3.5 mm plated figure: chamfered navy plates for helmet, trunk, pelvis, legs and boots, turned arms, a cyan visor band across the face, the apron as one teal front under a magenta waist band, a glowing white cup and a teal jug in the hands.", de: "Eine 3,5 mm große Plattenfigur: gefaste marineblaue Platten für Helm, Rumpf, Becken, Beine und Stiefel, gedrehte Arme, ein cyanfarbenes Visierband über dem Gesicht, die Schürze als eine petrolfarbene Front unter einem magentafarbenen Taillenband, eine weiß glühende Tasse und ein petrolfarbenes Kännchen in den Händen." },
    proportions: { en: "Measured stature and extents; visor band 80 mm, waist band 60 mm and apron front 70 mm deep so they print at 0.12 to 0.16 mm.", de: "Gemessene Körperhöhe und Ausmaße; Visierband 80 mm, Taillenband 60 mm und Schürzenfront 70 mm tief, damit sie mit 0,12 bis 0,16 mm drucken." },
    simplified: { en: "The hand is one block, the two skirt panes are one, the whole cup glows, the helmet is a chamfered box.", de: "Die Hand ist ein Block, die zwei Schürzenbahnen sind eine, die ganze Tasse glüht, der Helm ist ein gefaster Kasten." },
    omitted: { en: "Top-knot, steam shard, pauldrons, joints, fingers, every seam and small light.", de: "Knotenmodul, Dampfscherbe, Schulterstücke, Gelenke, Finger, jede Fuge und jedes kleine Licht." },
  },
  {
    essence: { en: "The 1:500 body: helmet with visor band, neck, trunk, pelvis, the apron as two teal slabs, the waist band, tapered arms, block hands, thigh shells, shin plates and boot wedges, cup and jug as tapered octagons.", de: "Der 1:500-Körper: Helm mit Visierband, Hals, Rumpf, Becken, die Schürze als zwei petrolfarbene Scheiben, das Taillenband, verjüngte Arme, Blockhände, Oberschenkelschalen, Schienbeinplatten und Stiefelkeile, Tasse und Kännchen als verjüngte Achtecke." },
    proportions: { en: "Extents of the measured body at rest.", de: "Ausmaße des gemessenen Körpers in Ruhe." },
    simplified: { en: "One shell per bone, the skirt slab shared by both thighs.", de: "Eine Schale je Knochen, die Schürzenscheibe von beiden Oberschenkeln getragen." },
    omitted: { en: "Top-knot, steam crystal, joints, fingers, lights other than visor, waist band and cup.", de: "Knotenmodul, Dampfkristall, Gelenke, Finger, Lichter außer Visier, Taillenband und Tasse." },
  },
);
const helmetSections = {
  50: [-0.013,0.74,[-0.063,0.053],[-0.024,0.107],[0.074,0.11],[0.121,0.089],[0.159,0.055]],
  100: [-0.013,0.74,[-0.063,0.052],[-0.017,0.109],[0.086,0.108],[0.13,0.081],[0.159,0.054]],
  200: [-0.013,0.75,[-0.063,0.052],[-0.012,0.107],[0.102,0.106],[0.159,0.052]],
  500: [-0.013,0.76,[-0.063,0.048],[0.002,0.107],[0.091,0.106],[0.159,0.048]],
} as const;
const chestSections = {
  50: [-0.02,1.18,[0.002,0.089],[0.054,0.119],[0.207,0.121],[0.266,0.1],[0.293,0.061]],
  100: [-0.02,1.18,[0.002,0.09],[0.065,0.12],[0.206,0.121],[0.271,0.094],[0.293,0.061]],
  200: [-0.019,1.18,[-0.171,0.092],[-0.095,0.112],[0.19,0.12],[0.255,0.097],[0.294,0.057]],
  500: [-0.009,1.2,[-0.173,0.088],[-0.07,0.114],[0.188,0.119],[0.294,0.057]],
} as const;
for(const sheet of a.sheets){
  panel(sheet, "helmet", helmetSections[sheet.scale]);
  panel(sheet, sheet.scale <= 100 ? "chest" : "trunk", chestSections[sheet.scale]);
}
a.write({ en: "Drawn and modelled by hand for the futuristic style on the rig of the asset at four scales; arms, hands, top-knot, cup and jug are turned and prismatic solids on their bones so they read in every view and pose; legs, trunk and head are plates on their bones.", de: "Von Hand für den futuristischen Stil auf dem Rig des Assets in vier Maßstäben gezeichnet und modelliert; Arme, Hände, Knotenmodul, Tasse und Kännchen sind Dreh- und Prismenkörper auf ihren Knochen, damit sie in jeder Ansicht und Pose stimmen; Beine, Rumpf und Kopf sind Platten auf ihren Knochen." });
