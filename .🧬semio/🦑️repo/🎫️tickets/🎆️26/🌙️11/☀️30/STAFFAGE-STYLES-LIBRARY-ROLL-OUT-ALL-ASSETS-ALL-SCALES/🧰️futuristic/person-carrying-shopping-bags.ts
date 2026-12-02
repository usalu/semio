/** 🛍️ The person carrying shopping bags, handcrafted futuristic at 1:50, 1:100, 1:200 and 1:500: a shopper in a plated long coat (two skirt shells on the thighs, waist ring, faceted chest shell with a cyan lapel light), a magenta collar ring for the scarf, a visor helmet, and the two bags as hologram crates with a cyan belt on light tethers, a glowing baton standing out of the left one.
 * Trunk, head and skirts are faceted shells about their bones (chamfered from the side and from ahead, octagons from above); heights are floor heights (the rig stands on the floor).
 */
import { Atelier, box } from "./🧰️bench-b.ts";
import type { Scale, Sheet, V } from "./🧰️bench-b.ts";
import { shell, wall } from "./🧰️bench-d.ts";

const a = new Atelier("👤️humans/person-carrying-shopping-bags", { "hull-deep": "wool-trouser", hull: "wool-coat", "hull-lift": "wool-coat", holo: "kraft-paper", visor: "skin", cyan: "wool-coat", magenta: "wool-scarf", glow: "bread-crust" });
const skin = { material: "skin" }, shoe = { material: "leather-shoe" }, hair = { material: "hair" }, paper = { material: "kraft-paper" }, twist = { material: "paper-twist" };
const SIDES = [["l", 1], ["r", -1]] as const;
const CRATE: V[] = [[0.135, -0.16], [0.135, 0.16], [0.41, 0.16], [0.45, 0.12], [0.45, -0.12], [0.41, -0.16]];
const TETHER: V[] = [[0, -0.012], [0, 0.012], [0.14, 0.058], [0.14, 0.036], [0.035, 0], [0.14, -0.036], [0.14, -0.058]];
const BATON: V[] = [[0.03, 0.105], [0.05, 0.083], [0.3, 0.083], [0.3, 0.127], [0.05, 0.127]];
const LAPEL: V[] = [[0.05, 0], [0.25, 0.085], [0.25, 0.06], [0.085, 0], [0.25, -0.06], [0.25, -0.085]];

/** 🧍️ 1:50 (plate level) and 1:100 (panel level). */
function detailed(s: Sheet, fine: boolean): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    s.lathe(`thigh-${side}`, `thigh-core-${side}`, "hull-deep", [zl - 0.1, 1.9, 1.9], [[0.36, 0.068], [0.45, 0.06]], { far });
    if (fine) {
      shell(s, `thigh-${side}`, `skirt-${side}`, "hull-lift", [zl, 2.5, 2.2], [[0, 0.125], [0.03, 0.142], [0.34, 0.15], [0.365, 0.15], [0.4, 0.118]], { ls: 0.68, at: [0, w * 0.012], far });
    } else {
      s.prism(`thigh-${side}`, `skirt-${side}`, "hull-lift", [zl, 2.5, 2.2],
        [[0,-0.095],[0.036,-0.126],[0.305,-0.1],[0.377,-0.075],[0.378,0.07],[0.31,0.098],[0.048,0.127],[0,0.096]],
        w * 0.012 - 0.084, w * 0.012 + 0.084, { far });
    }
    if (fine) shell(s, `thigh-${side}`, `hem-light-${side}`, "cyan", [zl + 0.05, 2.55, 2.25], [[0.345, 0.1535], [0.363, 0.1535]], { ls: 0.68, at: [0, w * 0.012] });
    s.lathe(`shank-${side}`, `knee-joint-${side}`, "hull-deep", [zl - 0.2, 1.8, 1.4], [[-0.03, 0.05], [0.03, 0.05]], { far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", [zl + 0.1, 2.1, 1.5], fine ? [[0.03, 0.066], [0.11, 0.074], [0.36, 0.05], [0.4, 0.042]] : [[0.03, 0.07], [0.11, 0.074], [0.4, 0.046]], { far })
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", [zl + 0.4, 2.4, 1], fine ? [[-0.062, 0.014], [0.168, 0.014], [0.168, 0.05], [0.09, 0.1], [0.06, 0.16], [-0.05, 0.16], [-0.062, 0.09]] : [[-0.062, 0], [0.168, 0], [0.168, 0.05], [0.09, 0.1], [0.06, 0.16], [-0.05, 0.16], [-0.062, 0.09]], w * 0.037, w * 0.141, shoe)
      .slab(`toe-${side}`, `toe-${side}`, "hull-deep", [zl + 0.45, 2.5, 1.1], fine ? [[0.166, 0.014], [0.218, 0.014], [0.236, 0.026], [0.236, 0.04], [0.166, 0.056]] : [[0.166, 0], [0.218, 0], [0.236, 0.018], [0.236, 0.04], [0.166, 0.056]], w * 0.037, w * 0.141, shoe);
    if (fine)
      s.slab(`foot-${side}`, `sole-${side}`, "magenta", [zl + 0.5, 2.6, 0.9], box(-0.064, 0, 0.167, 0.016), w * 0.034, w * 0.144, shoe)
        .slab(`toe-${side}`, `toe-sole-${side}`, "magenta", [zl + 0.55, 2.65, 0.95], box(0.167, 0, 0.228, 0.016), w * 0.034, w * 0.144, shoe);
    s.lathe(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", [za - 0.2, 3.8, 2.3], [[-0.03, 0.036], [0.03, 0.036]], { far });
    if (fine)
      s.lathe(`arm-${side}`, `arm-${side}`, "hull", [za, 4, 2.4], [[0.07, 0.058], [0.3, 0.05], [0.318, 0.034]], { far })
        .lathe(`arm-${side}`, `pauldron-${side}`, "hull-lift", [za + 0.3, 4.3, 5], [[-0.04, 0.038], [-0.01, 0.07], [0.058, 0.07], [0.088, 0.038]], { far })
        .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", [za + 0.1, 4.1, 2.5], [[0.02, 0.046], [0.085, 0.056], [0.228, 0.044], [0.25, 0.03]], { far })
        .lathe(`forearm-${side}`, `cuff-light-${side}`, "cyan", [za + 0.2, 4.2, 2.6], [[0.188, 0.0575], [0.21, 0.0555]]);
    else
      s.lathe(`arm-${side}`, `arm-${side}`, "hull", [za, 4, 5], [[-0.04, 0.038], [-0.01, 0.07], [0.058, 0.07], [0.088, 0.056], [0.318, 0.046]], { far })
        .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", [za + 0.1, 4.1, 2.5], [[0.02, 0.052], [0.25, 0.04]], { far })
        .lathe(`forearm-${side}`, `cuff-light-${side}`, "cyan", [za + 0.2, 4.2, 2.6], [[0.18, 0.0555], [0.215, 0.0535]]);
    s.prism(`hand-${side}`, `hand-${side}`, "hull-deep", [za + 0.15, 4.15, 2.55], [[-0.01, -0.04], [-0.01, 0.04], [0.06, 0.045], [0.1, 0.028], [0.1, -0.028], [0.07, -0.043]], -0.02, 0.02, skin);
    if (fine) s.prism(`hand-${side}`, `thumb-${side}`, "hull", [za + 0.16, 4.16, 2.56], [[0.012, 0.03], [0.012, 0.052], [0.075, 0.056], [0.088, 0.044], [0.05, 0.03]], w > 0 ? -0.03 : 0.012, w > 0 ? -0.012 : 0.03, { ...skin, far });
    const zb = far ? 0.5 : 6.5;
    s.prism(`bag-${side}`, `tether-${side}`, "cyan", [zb, 4.4, 2.7], TETHER, -0.008, 0.008, twist)
      .prism(`bag-${side}`, `crate-${side}`, "holo", [zb + 0.1, 4.5, 2.8], CRATE, -0.09, 0.09, { ...paper, role: "body" })
      .prism(`bag-${side}`, `crate-rim-${side}`, "hull-lift", [zb + 0.2, 4.6, 2.75], box(0.122, -0.166, 0.165, 0.166, 0.012), -0.096, 0.096, { ...paper, far })
      .prism(`bag-${side}`, `crate-belt-${side}`, "cyan", [zb + 0.25, 4.65, 2.85], fine ? box(0.29, -0.1645, 0.31, 0.1645) : box(0.285, -0.1645, 0.315, 0.1645), -0.0945, 0.0945, paper);
    if (fine) s.prism(`bag-${side}`, `crate-keel-${side}`, "hull-deep", [zb + 0.22, 4.62, 2.75], [[0.425, -0.146], [0.425, 0.146], [0.452, 0.119], [0.452, -0.119]], -0.094, 0.094, { ...paper, far });
  }
  s.prism("bag-l", "baton", "glow", [0.55, 4.45, 3], BATON, -0.022, 0.022);
  shell(s, "pelvis", "pelvis", "hull-deep", [3, 1, 3.5], [[-0.1, 0.085], [-0.055, 0.118], [0.09, 0.118]], { ls: 1.42 });
  if (fine) {
    shell(s, "lumbar", "waist", "hull", [3.2, 3, 3.6], [[0.005, 0.124], [0.03, 0.134], [0.145, 0.13], [0.168, 0.118]], { ls: 1.43 });
    shell(s, "torso", "chest", "hull-lift", [3.5, 3.5, 4], [[0.005, 0.124], [0.04, 0.146], [0.2, 0.146], [0.262, 0.108], [0.296, 0.07]], { ls: 1.46 });
    s.slab("torso", "breast-plate", "hull", [3.6, 3.45, 4.1], [[0.13, 1.3], [0.158, 1.325], [0.158, 1.45], [0.13, 1.478]], -0.105, 0.105)
      .slab("lumbar", "belt-light", "cyan", [3.3, 3.1, 3.7], box(-0.14, 1.19, 0.14, 1.205), -0.197, 0.197);
  } else shell(s, "torso", "chest", "hull-lift", [3.5, 3.5, 4], [[-0.17, 0.124], [-0.14, 0.134], [-0.02, 0.13], [0.04, 0.146], [0.2, 0.146], [0.262, 0.108], [0.296, 0.07]], { ls: 1.46 });
  wall(s, "torso", "lapel-light", "cyan", [3.7, 3.7, 4.2], LAPEL, fine ? -0.166 : -0.156, -0.14);
  s.slab("torso", "spine-light", "cyan", [3.7, 3.3, 4.4], box(-0.158, 1.3, -0.144, 1.45), -0.025, 0.025);
  shell(s, "neck", "neck", "hull-deep", [3.3, 3.1, 4.6], [[0.02, 0.056], [0.12, 0.05]], skin);
  shell(s, "neck", "scarf", "magenta", [3.8, 3.8, 4.7], fine ? [[-0.012, 0.07], [0.008, 0.09], [0.05, 0.09], [0.07, 0.07]] : [[-0.012, 0.074], [0.008, 0.09], [0.07, 0.074]], { ls: 1.05 });
  shell(s, "head", "helmet", "hull-lift", [4, 6, 6], fine ? [[-0.07, 0.05], [-0.03, 0.09], [0.02, 0.1], [0.095, 0.104], [0.128, 0.078], [0.153, 0.04]] : [[-0.07, 0.05], [-0.03, 0.094], [0.095, 0.104], [0.153, 0.046]], { ls: 0.8, ...hair });
  s.slab("head", "visor", "cyan", [4.2, 6.2, 5.8], [[0.02, 1.668], [0.121, 1.658], [0.121, 1.718], [0.1, 1.74], [0.034, 1.74]], -0.088, 0.088, skin);
  if (fine) s.slab("head", "crest", "hull", [4.1, 6.1, 6.1], [[-0.1, 1.72], [-0.06, 1.775], [0.05, 1.8], [0.02, 1.812], [-0.07, 1.8], [-0.112, 1.74]], -0.014, 0.014, hair);
  shell(s, "torso", "shard", "holo", [6.8, 5.5, 6.5], [[0.38, 0.004], [0.43, 0.036], [0.45, 0.036], [0.5, 0.004]], { at: [0.125, -0.2], role: "body" });
}

/** 🧍️ 1:200 (module level): one module per rigid group, the helmet raised; visor band, collar ring and crate belts are the lights. */
function small(s: Sheet): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6, zb = far ? 0.5 : 6.5;
    shell(s, `thigh-${side}`, `skirt-${side}`, "hull", [zl, 2.5, 2.2], [[0, 0.13], [0.36, 0.15], [0.4, 0.11], [0.45, 0.07]], { ls: 0.68, at: [0, w * 0.012], far });
    s.lathe(`shank-${side}`, `shank-${side}`, "hull", [zl + 0.1, 2.1, 1.5], [[0, 0.074], [0.4, 0.05]], { far })
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", [zl + 0.4, 2.4, 1], [[-0.062, 0], [0.166, 0], [0.166, 0.056], [0.06, 0.16], [-0.05, 0.16], [-0.062, 0.09]], w * 0.037, w * 0.141, shoe)
      .slab(`toe-${side}`, `toe-${side}`, "hull-deep", [zl + 0.45, 2.5, 1.1], [[0.166, 0], [0.2, 0], [0.236, 0.036], [0.166, 0.056]], w * 0.037, w * 0.141, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", [za, 4, 5], [[-0.035, 0.066], [0.08, 0.066], [0.32, 0.048]], { far })
      .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull", [za + 0.1, 4.1, 2.5], [[0, 0.052], [0.25, 0.04]], { far })
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", [za + 0.15, 4.15, 2.55], [[-0.01, -0.04], [-0.01, 0.04], [0.07, 0.04], [0.1, 0.01], [0.07, -0.04]], -0.03, 0.03, skin)
      .prism(`bag-${side}`, `crate-${side}`, "holo", [zb + 0.1, 4.5, 2.8], [[0.1, -0.12], [0.1, 0.12], [0.14, 0.16], [0.4, 0.16], [0.45, 0.11], [0.45, -0.11], [0.4, -0.16], [0.14, -0.16]], -0.09, 0.09, { ...paper, role: "body" })
      .prism(`bag-${side}`, `crate-belt-${side}`, "cyan", [zb + 0.25, 4.65, 2.85], box(0.26, -0.166, 0.31, 0.166), -0.096, 0.096, paper);
  }
  s.prism("bag-l", "baton", "glow", [0.55, 4.45, 3], [[0.0, 0.075], [0.0, 0.135], [0.2, 0.135], [0.2, 0.075]], -0.03, 0.03);
  shell(s, "pelvis", "pelvis", "hull-deep", [3, 1, 3.5], [[-0.1, 0.085], [-0.055, 0.118], [0.1, 0.118]], { ls: 1.42 });
  shell(s, "torso", "trunk", "hull", [3.5, 3.5, 4], [[-0.17, 0.124], [0.04, 0.146], [0.2, 0.146], [0.296, 0.07]], { ls: 1.46 });
  shell(s, "neck", "scarf", "magenta", [3.8, 3.8, 4.7], [[-0.01, 0.09], [0.07, 0.09]], { ls: 1.05 });
  shell(s, "head", "helmet", "hull-lift", [4, 6, 6], [[-0.07, 0.055], [-0.02, 0.104], [0.1, 0.104], [0.153, 0.05]], { ls: 0.8, ...hair });
  s.slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(0.02, 1.655, 0.123, 1.735), -0.09, 0.09, skin);
  shell(s, "torso", "shard", "holo", [6.8, 5.5, 6.5], [[0.37, 0.01], [0.435, 0.045], [0.5, 0.01]], { at: [0.118, -0.2], role: "body" });
}

/** 🧍️ 1:500 (glyph level): helmet with a cyan visor band over a trunk shell, coat plates, limbs, and the two crates as teal plates. */
function tiny(s: Sheet): void {
  for (const [side, w] of SIDES) {
    const zl = side === "l" ? 2 : 5, za = side === "l" ? 1 : 6;
    shell(s, `thigh-${side}`, `skirt-${side}`, "hull", [zl, 2.5, 2.2], [[0, 0.13], [0.34, 0.15], [0.44, 0.08]], { ls: 0.68, at: [0, w * 0.012] });
    s.lathe(`shank-${side}`, `shank-${side}`, "hull-deep", [zl + 0.1, 2.1, 1.5], [[0, 0.074], [0.4, 0.054]])
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", [zl + 0.4, 2.4, 1], [[-0.062, 0], [0.19, 0], [0.236, 0.046], [0.06, 0.16], [-0.062, 0.16]], w * 0.037, w * 0.141, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull-deep", [za, 4, 5], [[-0.035, 0.066], [0.33, 0.052]])
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", [za + 0.1, 4.1, 2.5], [[0, 0.054], [0.35, 0.042]])
      .prism(`bag-${side}`, `crate-${side}`, "holo", [side === "l" ? 0.6 : 6.6, 4.5, 2.8], [[0.1, -0.08], [0.1, 0.08], [0.18, 0.16], [0.37, 0.16], [0.45, 0.08], [0.45, -0.08], [0.37, -0.16], [0.18, -0.16]], -0.09, 0.09, { ...paper, role: "body" });
  }
  shell(s, "pelvis", "pelvis", "hull-deep", [3, 1, 3.5], [[-0.1, 0.085], [-0.055, 0.118], [0.1, 0.118]], { ls: 1.42 });
  shell(s, "torso", "trunk", "hull", [3.5, 3.5, 4], [[-0.17, 0.124], [0.04, 0.146], [0.2, 0.146], [0.3, 0.07]], { ls: 1.46 });
  shell(s, "head", "helmet", "hull", [4, 6, 6], [[-0.09, 0.05], [-0.036, 0.104], [0.099, 0.104], [0.153, 0.05]], { ls: 0.8, ...hair });
  s.slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(0.0, 1.65, 0.122, 1.735), -0.088, 0.088, skin);
}

const T = (en: string, de: string) => ({ en, de });
const sheets: Record<Scale, () => void> = {
  50: () => {
    const s = a.sheet(50);
    detailed(s, true);
    s.decide(
      {
        essence: T("A shopper in a plated long coat: two skirt shells with a cyan hem light over dark thigh cores, greaves, boots on magenta soles, a waist ring with a cyan belt light, a faceted chest shell with breast plate, cyan lapel light and spine light, pauldrons, gauntlets with cyan cuffs, the scarf as a magenta collar ring, a helmet with crest whose face is a cyan visor, a hologram shard over the shoulder, and the bags as two hologram crates with rim, keel and cyan belt hanging on light tethers, a glowing baton (the baguette) standing out of the left one.", "Eine Einkäuferin im langen Plattenmantel: zwei Schoßschalen mit cyanfarbenem Saumlicht über dunklen Oberschenkelkernen, Beinschienen, Stiefel auf magentafarbenen Sohlen, ein Taillenring mit cyanfarbenem Gürtellicht, eine facettierte Brustschale mit Brustplatte, cyanfarbenem Reverslicht und Rückenlicht, Schulterstücke, Stulpen mit cyanfarbenen Manschetten, der Schal als magentafarbener Kragenring, ein Helm mit Kamm, dessen Gesicht ein cyanfarbenes Visier ist, eine Hologrammscherbe über der Schulter und die Taschen als zwei Hologrammkisten mit Rand, Kiel und cyanfarbenem Gürtel an Lichtleinen, aus der linken ragt ein leuchtender Stab (das Baguette)."),
        proportions: T("Stature 1.81 m, 0.43 m across the chest, the measured joints; the crates keep the 0.32 by 0.18 m of the bags and hang 0.45 m below the hands; every edge straight, round sections octagons.", "Körperhöhe 1,81 m, 0,43 m über die Brust, die gemessenen Gelenke; die Kisten behalten die 0,32 mal 0,18 m der Taschen und hängen 0,45 m unter den Händen; jede Kante gerade, runde Querschnitte Achtecke."),
        simplified: T("Trunk, skirts and helmet are faceted shells about their bones, chamfered from the side and from ahead and octagonal from above; limbs are turned about their bones; the hand is a fist block with a thumb.", "Rumpf, Schöße und Helm sind facettierte Schalen um ihre Knochen, von der Seite und von vorn gefast und von oben achteckig; Glieder sind um ihre Knochen gedreht; die Hand ist ein Faustblock mit Daumen."),
        omitted: T("Face, hair, coat buttons and pockets, single fingers, the twist of the handles, the leek.", "Gesicht, Haar, Mantelknöpfe und Taschen, einzelne Finger, die Drehung der Henkel, der Lauch."),
      },
      {
        essence: T("The same shopper as a body: octagonal skirt, waist, chest and helmet shells, octagonal limbs with open knee and elbow joints, proud lights, crates as chamfered prisms with rim, keel and belt.", "Dieselbe Einkäuferin als Körper: achteckige Schoß-, Taillen-, Brust- und Helmschalen, achteckige Glieder mit offenen Knie- und Ellbogengelenken, vorstehende Lichter, Kisten als gefaste Prismen mit Rand, Kiel und Gürtel."),
        proportions: T("Extents of the measured body at rest; octagons of the drawn flat-to-flat widths.", "Ausmaße des gemessenen Körpers in Ruhe; Achtecke der gezeichneten Schlüsselweiten."),
        simplified: T("One rigid shell per bone, each a stack of tapered octagonal rings.", "Eine starre Schale je Knochen, jede ein Stapel verjüngter Achteckringe."),
        omitted: T("Face, single fingers, seams without volume.", "Gesicht, einzelne Finger, Fugen ohne Volumen."),
      },
    );
  },
  100: () => {
    const s = a.sheet(100);
    detailed(s, false);
    s.decide(
      {
        essence: T("The plated shopper in panels: skirt shells over thigh cores, greaves, boots, one trunk shell from hip to shoulder with lapel and spine light, arms with gauntlets and cyan cuffs, fist blocks, the magenta collar ring, the visor helmet, the shard, and the hologram crates with rim and cyan belt on light tethers, the glowing baton.", "Die Platten-Einkäuferin in Paneelen: Schoßschalen über Oberschenkelkernen, Beinschienen, Stiefel, eine Rumpfschale von der Hüfte bis zur Schulter mit Revers- und Rückenlicht, Arme mit Stulpen und cyanfarbenen Manschetten, Faustblöcke, der magentafarbene Kragenring, der Visierhelm, die Scherbe und die Hologrammkisten mit Rand und cyanfarbenem Gürtel an Lichtleinen, der leuchtende Stab."),
        proportions: T("Joints and extents of 1:50; cuff and crate belts widened to 30 mm.", "Gelenke und Ausmaße von 1:50; Manschetten und Kistengürtel auf 30 mm verbreitert."),
        simplified: T("Waist and chest are one shell on the torso, pauldron and arm one shell, the shells have fewer steps.", "Taille und Brust sind eine Schale am Rumpf, Schulterstück und Arm eine Schale, die Schalen haben weniger Stufen."),
        omitted: T("Hem and belt light, breast plate, soles, crest, thumb, crate keel.", "Saum- und Gürtellicht, Brustplatte, Sohlen, Kamm, Daumen, Kistenkiel."),
      },
      {
        essence: T("The 1:100 body: one octagonal shell per part, crates with rim and belt.", "Der 1:100-Körper: eine achteckige Schale je Teil, Kisten mit Rand und Gürtel."),
        proportions: T("Extents of the 1:50 body.", "Ausmaße des 1:50-Körpers."),
        simplified: T("Shells with fewer rings; boots stand without a separate sole.", "Schalen mit weniger Ringen; Stiefel ohne eigene Sohle."),
        omitted: T("Small lights, crest, thumb, keel.", "Kleine Lichter, Kamm, Daumen, Kiel."),
      },
    );
  },
  200: () => {
    const s = a.sheet(200);
    small(s);
    s.decide(
      {
        essence: T("A plated shopper in modules: coat skirts tapering to the knee, shins, boots, pelvis, one trunk shell, a magenta collar ring, arms, gauntlets and block hands, the raised helmet with a cyan visor band, the shard, and two teal crates with a cyan belt, the baton as a glowing block.", "Eine Platten-Einkäuferin in Modulen: zum Knie verjüngte Mantelschöße, Schienbeine, Stiefel, Becken, eine Rumpfschale, ein magentafarbener Kragenring, Arme, Stulpen und Blockhände, der erhabene Helm mit cyanfarbenem Visierband, die Scherbe und zwei petrolfarbene Kisten mit cyanfarbenem Gürtel, der Stab als leuchtender Block."),
        proportions: T("Measured joints and extents; visor band 80 mm, collar ring 80 mm, crate belt 50 mm so they print.", "Gemessene Gelenke und Ausmaße; Visierband 80 mm, Kragenring 80 mm, Kistengürtel 50 mm, damit sie drucken."),
        simplified: T("Skirt and thigh are one module, crate and handle one prism, two navy steps and the raised helmet.", "Schoß und Oberschenkel sind ein Modul, Kiste und Henkel ein Prisma, zwei Marinestufen und der erhabene Helm."),
        omitted: T("Open joints, tethers, rims, cuffs, lapel and spine light, neck.", "Offene Gelenke, Leinen, Ränder, Manschetten, Revers- und Rückenlicht, Hals."),
      },
      {
        essence: T("The 1:200 body: octagonal modules for skirts, shins, trunk, helmet and arms, boot wedges, crates with belt.", "Der 1:200-Körper: achteckige Module für Schöße, Schienbeine, Rumpf, Helm und Arme, Stiefelkeile, Kisten mit Gürtel."),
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
        essence: T("A 3.6 mm navy glyph: helmet with a cyan visor band over a faceted trunk, two coat plates, shins and boots, arm plates, and the two bags as teal octagons at the hands.", "Eine 3,6 mm große marineblaue Glyphe: Helm mit cyanfarbenem Visierband über einem facettierten Rumpf, zwei Mantelplatten, Schienbeine und Stiefel, Armplatten und die zwei Taschen als petrolfarbene Achtecke an den Händen."),
        proportions: T("Measured stature and extents; chamfers of 50 to 80 mm.", "Gemessene Körperhöhe und Ausmaße; Fasen von 50 bis 80 mm."),
        simplified: T("Forearm and hand are one plate, boot and toe one wedge, far limbs take the colour of the near ones.", "Unterarm und Hand sind eine Platte, Stiefel und Zehe ein Keil, ferne Glieder tragen die Farbe der nahen."),
        omitted: T("Magenta, shard, baton, belts, neck, every light but the visor band.", "Magenta, Scherbe, Stab, Gürtel, Hals, jedes Licht außer dem Visierband."),
      },
      {
        essence: T("The 1:500 body: helmet and trunk shells, pelvis, coat shells, tapered limbs, boot wedges, two crate prisms.", "Der 1:500-Körper: Helm- und Rumpfschale, Becken, Mantelschalen, verjüngte Glieder, Stiefelkeile, zwei Kistenprismen."),
        proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
        simplified: T("One solid or ring stack per plate of the drawing.", "Ein Körper oder Ringstapel je Platte der Zeichnung."),
        omitted: T("Everything below 0.1 m.", "Alles unter 0,1 m."),
      },
    );
  },
};
for (const scale of [50, 100, 200, 500] as const) sheets[scale]();
a.write(T("Drawn and modelled by hand for the futuristic style on the rig of the asset at four scales; trunk, skirts and helmet are faceted shells about their bones, limbs turned and crates prismatic solids, the same in the three drawings and in the body, so the walk and every pose read in all views.", "Von Hand für den futuristischen Stil auf dem Rig des Assets in vier Maßstäben gezeichnet und modelliert; Rumpf, Schöße und Helm sind facettierte Schalen um ihre Knochen, Glieder gedreht und Kisten prismatische Körper, in den drei Zeichnungen und im Körper dieselben, sodass der Gang und jede Pose in allen Ansichten stimmen."));
