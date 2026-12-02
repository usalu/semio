/** 👷️ The construction worker with a shovel, handcrafted futuristic at 1:50, 1:100, 1:200 and 1:500: a broad plated worker whose hi-vis vest is two cyan light bands round waist and chest, a hard-hat helmet with a peak over a cyan visor, mitt gauntlets, safety boots with raised toe caps on magenta soles, and a shovel whose blade is a hologram plate with a cyan core that hovers clear of the shaft. `bun construction-worker-with-shovel.ts` writes the rendition.
 * Every part is one solid on its bone, drawn and modelled from the same numbers, because digging bends and twists every joint. Heights are floor heights (the rig is rooted at the hip, 0.929 m up).
 */
import { Atelier, box, octagon } from "./🧰️bench-b.ts";
import { panel } from "./figure-panels.ts";
import type { Scale, Sheet, V } from "./🧰️bench-b.ts";

const a = new Atelier("👤️humans/construction-worker-with-shovel", { "hull-deep": "cotton-clothing", hull: "cotton-clothing", "hull-lift": "hi-vis-polyester", holo: "blade-steel", visor: "skin", cyan: "retroreflective", magenta: "hi-vis-polyester", glow: "retroreflective" });
a.datum = 0.929;
const shoe = { material: "leather-shoe" }, hat = { material: "hdpe-shell" }, skin = { material: "skin" }, glove = { material: "glove" }, wood = { material: "ash-wood" }, grip = { material: "pp-grip" }, steel = { material: "blade-steel", role: "body" } as const;
const SIDES = [["l", 1], ["r", -1]] as const;
const HAT: V[] = [[-0.1, 1.56], [0.07, 1.56], [0.115, 1.605], [0.115, 1.7], [0.186, 1.7], [0.186, 1.715], [0.1, 1.76], [0.05, 1.797], [-0.07, 1.797], [-0.14, 1.74], [-0.14, 1.61]];
const HAT_SIDE: V[] = [[-0.08, 1.6], [0.08, 1.6], [0.115, 1.63], [0.115, 1.7], [0.14, 1.7], [0.14, 1.715], [0.08, 1.75], [-0.1, 1.75], [-0.125, 1.72], [-0.125, 1.63]];
const CHEST: V[] = [[-0.148, 1.25], [0.13, 1.25], [0.139, 1.32], [0.139, 1.45], [0.1, 1.515], [-0.07, 1.53], [-0.13, 1.5], [-0.15, 1.44]];
const FLANK: V[] = [[-0.14, 1.265], [0.12, 1.265], [0.128, 1.33], [0.128, 1.43], [0.09, 1.48], [-0.12, 1.48], [-0.142, 1.43]];
const CHEVRON: V[] = [[-0.07, 1.455], [0, 1.405], [0.07, 1.455], [0.07, 1.482], [0, 1.432], [-0.07, 1.482]];
const BLADE: V[] = [[0.96, -0.118], [0.96, 0.118], [1.08, 0.11], [1.17, 0.055], [1.21, 0], [1.17, -0.055], [1.08, -0.11]];
const MITT: V[] = [[-0.012, -0.045], [-0.012, 0.05], [0.1, 0.06], [0.165, 0.04], [0.18, 0], [0.165, -0.04], [0.09, -0.05]];

/** 🪏️ The shovel on its bone (u along the shaft, the blade in the bone plane): D-grip, shaft, socket and the hovering blade. */
function shovel(s: Sheet, level: Scale): void {
  s.lathe("shovel", "shaft", "hull", [6.8, 7, 7], level === 50 ? [[0.11, 0.021], [0.129, 0.021], [0.135, 0.019], [0.861, 0.019]] : [[0.11, 0.02], [0.861, 0.02]], wood);
  s.prism("shovel", "blade", "holo", [6.9, 7.1, 7.1], level >= 200 ? [[0.945, -0.118], [0.945, 0.118], [1.1, 0.118], [1.21, 0], [1.1, -0.118]] : BLADE, -0.006, 0.006, steel);
  if (level === 500) return;
  s.prism("shovel", "grip", "hull-deep", [6.7, 6.9, 6.9], level === 200 ? [[-0.017, -0.062], [0.03, -0.062], [0.11, -0.02], [0.11, 0.02], [0.03, 0.062], [-0.017, 0.062]] : box(-0.017, -0.062, 0.017, 0.062), -0.014, 0.014, grip);
  if (level === 200) return;
  s.prism("shovel", "grip-leg-a", "hull-deep", [6.71, 6.91, 6.91], [[0.005, -0.062], [0.03, -0.062], [0.11, -0.022], [0.095, -0.012]], -0.011, 0.011, grip)
    .prism("shovel", "grip-leg-b", "hull-deep", [6.71, 6.91, 6.91], [[0.005, 0.062], [0.095, 0.012], [0.11, 0.022], [0.03, 0.062]], -0.011, 0.011, grip)
    .lathe("shovel", "socket", "hull-lift", [6.85, 7.05, 7.05], [[0.855, 0.023], [0.915, 0.027], [0.94, 0.014]], steel)
    .prism("shovel", "blade-core", "cyan", [6.95, 7.15, 7.15], [[0.975, -0.01], [0.975, 0.01], [1.18, 0.005], [1.18, -0.005]], -0.011, 0.011, { material: "blade-steel" });
  if (level === 50) s.lathe("shovel", "shaft-light", "cyan", [6.82, 7.02, 7.02], [[0.46, 0.0215], [0.5, 0.0215]], wood);
}

/** 🧍️ 1:50 (plate level) and 1:100 (panel level). */
function detailed(s: Sheet, L: Scale): void {
  const fine = L === 50;
  const z = (k: number, f: number, p: number) => [k, f, p] as const;
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", z(zl, 2, 2), fine ? [[-0.02, 0.095], [0.03, 0.105], [0.3, 0.085], [0.4, 0.07]] : [[-0.02, 0.1], [0.03, 0.105], [0.4, 0.074]], { far })
      .lathe(`shank-${side}`, `knee-joint-${side}`, "hull-deep", z(zl - 0.2, 1.8, 1.4), [[-0.03, 0.055], [0.03, 0.055]], { far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z(zl + 0.1, 2.1, 1.5), fine ? [[0.03, 0.07], [0.1, 0.078], [0.3, 0.06], [0.33, 0.05]] : [[0.03, 0.074], [0.1, 0.078], [0.33, 0.054]], { far })
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", z(zl + 0.4, 2.4, 1), fine ? [[-0.083, 0.014], [0.135, 0.014], [0.135, 0.06], [0.075, 0.11], [0.07, 0.19], [-0.07, 0.19], [-0.083, 0.1]] : [[-0.083, 0], [0.135, 0], [0.135, 0.06], [0.075, 0.11], [0.07, 0.19], [-0.07, 0.19], [-0.083, 0.1]], w * 0.035, w * 0.15, shoe)
      .slab(`toe-${side}`, `toe-cap-${side}`, "hull-lift", z(zl + 0.45, 2.5, 1.1), fine ? [[0.13, 0.014], [0.2, 0.014], [0.219, 0.03], [0.219, 0.06], [0.2, 0.087], [0.13, 0.087]] : [[0.13, 0], [0.2, 0], [0.219, 0.02], [0.219, 0.06], [0.2, 0.087], [0.13, 0.087]], w * 0.035, w * 0.147, shoe);
    if (fine)
      s.prism(`shank-${side}`, `knee-pad-${side}`, "hull-lift", z(zl + 0.2, 2.2, 1.6), [[-0.045, 0.04], [-0.03, 0.078], [0.04, 0.084], [0.062, 0.062], [0.03, 0.04]], -0.045, 0.045, { far })
        .slab(`foot-${side}`, `sole-${side}`, "magenta", z(zl + 0.5, 2.6, 0.9), box(-0.085, 0, 0.133, 0.016), w * 0.031, w * 0.154, shoe)
        .slab(`toe-${side}`, `toe-sole-${side}`, "magenta", z(zl + 0.55, 2.65, 0.95), box(0.13, 0, 0.215, 0.016), w * 0.031, w * 0.151, shoe);
    s.lathe(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", z(za - 0.2, 3.8, 2.2), [[-0.03, 0.034], [0.034, 0.034]], { far });
    if (fine)
      s.lathe(`upper-arm-${side}`, `arm-${side}`, "hull", z(za, 4, 2.4), [[0.07, 0.054], [0.28, 0.048], [0.3, 0.034]], { far })
        .lathe(`upper-arm-${side}`, `pauldron-${side}`, "hull-lift", z(za + 0.3, 4.3, 5), [[-0.034, 0.034], [-0.006, 0.066], [0.054, 0.066], [0.082, 0.034]], { far })
        .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", z(za + 0.1, 4.1, 2.5), [[0.016, 0.046], [0.085, 0.052], [0.23, 0.044], [0.25, 0.032]], { ...glove, far })
        .lathe(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", z(za + 0.2, 4.2, 2.6), [[0.1, 0.0535], [0.13, 0.0525]], glove);
    else
      s.lathe(`upper-arm-${side}`, `arm-${side}`, "hull", z(za, 4, 5), [[-0.034, 0.034], [-0.006, 0.066], [0.054, 0.066], [0.082, 0.052], [0.3, 0.046]], { far })
        .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", z(za + 0.1, 4.1, 2.5), [[0.016, 0.05], [0.25, 0.04]], { ...glove, far })
        .lathe(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", z(za + 0.2, 4.2, 2.6), [[0.1, 0.0535], [0.14, 0.0525]], glove);
    s.prism(`hand-${side}`, `mitt-${side}`, "hull-deep", z(za + 0.15, 4.15, 2.55), MITT, w > 0 ? -0.045 : -0.03, w > 0 ? 0.03 : 0.045, glove);
  }
  s.slab("pelvis", "pelvis", "hull-deep", [3, 1, 3.5], box(-0.148, 0.83, 0.135, 1.04, 0.04), -0.19, 0.19)
    .slab("torso", "abdomen", "hull", [3.2, 3, 3.6], [[-0.14, 1.05], [0.125, 1.05], [0.13, 1.2], [-0.145, 1.2]], -0.17, 0.17)
    .slab("torso", "vest-band-waist", "cyan", [3.25, 3.05, 3.65], box(-0.152, 1.2, 0.137, fine ? 1.235 : 1.245), -0.178, 0.178)
    .slab("torso", "chest", "hull-lift", [3.5, 3.5, 4], CHEST, -0.12, 0.12)
    .slab("torso", "chest-flank-l", "hull-lift", [3.4, 3.4, 3.9], FLANK, 0.12, 0.197)
    .slab("torso", "chest-flank-r", "hull-lift", [3.4, 3.4, 3.9], FLANK, -0.197, -0.12)
    .slab("torso", "vest-band-chest", "cyan", [3.55, 3.55, 3.95], box(-0.154, 1.33, 0.143, fine ? 1.36 : 1.37), -0.2, 0.2)
    .slab("neck", "neck", "hull-deep", [3.3, 3.1, 4.6], [[-0.09, 1.5], [0.02, 1.5], [0.035, 1.62], [-0.075, 1.62]], -0.055, 0.055, skin)
    .slab("head", "hard-hat", "hull-lift", [4, 6, 6], HAT, -0.06, 0.06, hat)
    .slab("head", "hard-hat-l", "hull-lift", [3.95, 5.9, 5.9], HAT_SIDE, 0.06, 0.114, hat)
    .slab("head", "hard-hat-r", "hull-lift", [3.95, 5.9, 5.9], HAT_SIDE, -0.114, -0.06, hat)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], [[0.02, 1.635], [0.12, 1.62], [0.12, 1.69], [0.035, 1.69]], -0.095, 0.095, skin);
  s.on("front").strip("torso", "chevron", "magenta", 3.7, CHEVRON);
  s.on("elevation").strip("torso", "chevron", "magenta", 3.7, box(0.115, 1.405, 0.147, 1.482));
  s.on("plan").strip("torso", "chevron", "magenta", 4.4, box(0.125, -0.07, 0.147, 0.07));
  s.fore("torso", "chevron", "magenta", CHEVRON, 0.135, 0.147);
  if (fine) {
    s.slab("head", "hat-ridge", "cyan", [4.3, 6.3, 6.3], [[-0.1, 1.79], [0.05, 1.797], [0.045, 1.808], [-0.09, 1.803]], -0.01, 0.01, hat);
    s.on("front").seam("torso", "chest-seam-l", "cyan", 3.6, [[0.12, 1.48], [0.12, 1.265]]).seam("torso", "chest-seam-r", "cyan", 3.6, [[-0.12, 1.48], [-0.12, 1.265]]);
    s.on("elevation").strip("head", "comm", "magenta", 4.35, octagon(-0.03, 1.66, 0.02));
    for (const [side, w] of SIDES) s.side("head", `comm-${side}`, "magenta", octagon(-0.03, 1.66, 0.02), w * 0.11, w * 0.121, hat);
  }
  shovel(s, L);
}

/** 🧍️ 1:200 (module level). */
function small(s: Sheet): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", [zl, 2, 2], [[-0.02, 0.1], [0.41, 0.07]], { far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", [zl + 0.1, 2.1, 1.5], [[0, 0.076], [0.34, 0.054]], { far })
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", [zl + 0.4, 2.4, 1], [[-0.083, 0], [0.18, 0], [0.219, 0.04], [0.219, 0.085], [0.075, 0.12], [0.07, 0.19], [-0.083, 0.19]], w * 0.035, w * 0.15, shoe)
      .lathe(`upper-arm-${side}`, `arm-${side}`, "hull", [za, 4, 5], [[-0.03, 0.064], [0.07, 0.064], [0.3, 0.046]], { far })
      .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull", [za + 0.1, 4.1, 2.5], [[0, 0.05], [0.26, 0.04]], { ...glove, far })
      .prism(`hand-${side}`, `mitt-${side}`, "hull-deep", [za + 0.15, 4.15, 2.55], [[-0.012, -0.048], [-0.012, 0.055], [0.14, 0.05], [0.18, 0], [0.14, -0.045]], -0.04, 0.04, glove);
  }
  s.slab("pelvis", "pelvis", "hull-deep", [3, 1, 3.5], box(-0.148, 0.83, 0.135, 1.05, 0.04), -0.19, 0.19)
    .slab("torso", "trunk", "hull", [3.5, 3.5, 4], [[-0.145, 1.05], [0.125, 1.05], [0.139, 1.32], [0.139, 1.47], [0.085, 1.524], [0.02, 1.524], [0.03, 1.61], [-0.075, 1.61], [-0.085, 1.524], [-0.11, 1.524], [-0.15, 1.484], [-0.15, 1.3]], -0.197, 0.197)
    .slab("torso", "vest-band", "cyan", [3.55, 3.55, 3.95], box(-0.158, 1.2, 0.147, 1.25), -0.205, 0.205)
    .slab("torso", "chest-node", "magenta", [3.7, 3.7, 4.4], box(0.115, 1.4, 0.149, 1.47), -0.06, 0.06)
    .slab("head", "hard-hat", "hull-lift", [4, 6, 6], [[-0.1, 1.56], [0.075, 1.56], [0.115, 1.6], [0.115, 1.69], [0.186, 1.69], [0.186, 1.72], [0.07, 1.797], [-0.1, 1.797], [-0.14, 1.757], [-0.14, 1.6]], -0.114, 0.114, hat)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(0.03, 1.61, 0.12, 1.69), -0.117, 0.117, skin);
  shovel(s, 200);
}

/** 🧍️ 1:500 (glyph level). */
function tiny(s: Sheet): void {
  for (const [side, w] of SIDES) {
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", [side === "l" ? 2 : 5, 2, 2], [[-0.02, 0.1], [0.41, 0.072]])
      .lathe(`shank-${side}`, `shank-${side}`, "hull-deep", [side === "l" ? 2.1 : 5.1, 2.1, 1.5], [[0, 0.076], [0.34, 0.056]])
      .slab(`foot-${side}`, `boot-${side}`, "hull-deep", [side === "l" ? 2.4 : 5.4, 2.4, 1], [[-0.083, 0], [0.175, 0], [0.219, 0.044], [0.219, 0.085], [0.07, 0.19], [-0.083, 0.19]], w * 0.035, w * 0.15, shoe)
      .lathe(`upper-arm-${side}`, `arm-${side}`, "hull-deep", [side === "l" ? 1 : 6, 4, 5], [[-0.03, 0.064], [0.3, 0.05]])
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", [side === "l" ? 1.1 : 6.1, 4.1, 2.5], [[0, 0.05], [0.44, 0.04]], glove);
  }
  s.slab("pelvis", "pelvis", "hull-deep", [3, 1, 3.5], box(-0.148, 0.83, 0.135, 1.06, 0.04), -0.19, 0.19)
    .slab("torso", "trunk", "hull", [3.5, 3.5, 4], [[-0.145, 1.05], [0.125, 1.05], [0.139, 1.32], [0.139, 1.44], [0.04, 1.54], [-0.05, 1.54], [-0.15, 1.44], [-0.15, 1.3]], -0.197, 0.197)
    .slab("head", "hard-hat", "hull", [4, 6, 6], [[-0.06, 1.56], [0.035, 1.56], [0.115, 1.64], [0.115, 1.69], [0.186, 1.69], [0.186, 1.72], [0.06, 1.797], [-0.06, 1.797], [-0.14, 1.717], [-0.14, 1.64]], -0.114, 0.114, hat)
    .slab("head", "visor", "cyan", [4.2, 6.2, 5.8], box(0.01, 1.6, 0.119, 1.68), -0.117, 0.117, skin);
  shovel(s, 500);
}

const T = (en: string, de: string) => ({ en, de });
const fifty = a.sheet(50);
detailed(fifty, 50);
fifty.decide(
  {
    essence: T("A broad plated worker: cargo thigh shells, knee pads, greaves and safety boots with raised toe caps on magenta soles, a stepped chest shell whose hi-vis vest is two cyan light bands round waist and chest with a magenta chevron between, pauldrons, glove gauntlets with a light band and mitt hands, a hard-hat helmet with a peak over a cyan visor and a cyan ridge; the shovel is a D-grip, an octagonal shaft with a light band, a socket and a hologram blade with a cyan core that hovers clear of the socket.", "Ein breiter Arbeiter in Platten: Cargo-Oberschenkelschalen, Knieschoner, Beinschienen und Sicherheitsstiefel mit erhabenen Zehenkappen auf magentafarbenen Sohlen, eine gestufte Brustschale, deren Warnweste zwei cyanfarbene Lichtbänder um Taille und Brust mit einem magentafarbenen Winkel dazwischen ist, Schulterstücke, Handschuhstulpen mit Lichtband und Fäustlingshände, ein Schutzhelm mit Schirm über einem cyanfarbenen Visier und cyanfarbenem Grat; die Schaufel besteht aus D-Griff, achteckigem Stiel mit Lichtband, Tülle und einem Hologrammblatt mit cyanfarbenem Kern, das frei vor der Tülle schwebt."),
    proportions: T("Stature 1.73 m to the hat ridge, 0.49 m over the pauldrons, the measured joints; the shovel is 1.21 m long with a blade 0.24 m wide; every edge straight, round sections octagons.", "Körperhöhe 1,73 m bis zum Helmgrat, 0,49 m über die Schulterstücke, die gemessenen Gelenke; die Schaufel ist 1,21 m lang mit 0,24 m breitem Blatt; jede Kante gerade, runde Querschnitte Achtecke."),
    simplified: T("Every part is a turned or prismatic solid on its bone so driving, prying and lifting read in all views; trunk and hat are plates pushed across in steps; the hand is one mitt; the blade is a flat plate in the plane of the shovel.", "Jedes Teil ist ein Dreh- oder Prismenkörper auf seinem Knochen, damit Einstechen, Hebeln und Heben in allen Ansichten stimmen; Rumpf und Helm sind gestuft quer geschobene Platten; die Hand ist ein Fäustling; das Blatt ist eine ebene Platte in der Schaufelebene."),
    omitted: T("Face, hair, vest zip and pockets, fingers, laces, the dish of the blade, soil.", "Gesicht, Haar, Westenreißverschluss und Taschen, Finger, Schnürsenkel, die Wölbung des Blatts, Erde."),
  },
  {
    essence: T("The same worker as a body: octagonal limb shells with open joints, knee pads, boots with toe caps on magenta soles, abdomen shell, proud vest bands, stepped chest with chevron, stepped hard hat with peak, visor, ridge and comm nodes, mitts, and the shovel with grip, shaft, socket and hovering blade with its proud core.", "Derselbe Arbeiter als Körper: achteckige Gliederschalen mit offenen Gelenken, Knieschoner, Stiefel mit Zehenkappen auf magentafarbenen Sohlen, Bauchschale, vorstehende Westenbänder, gestufte Brust mit Winkel, gestufter Schutzhelm mit Schirm, Visier, Grat und Funkknoten, Fäustlinge und die Schaufel mit Griff, Stiel, Tülle und schwebendem Blatt mit vorstehendem Kern."),
    proportions: T("Extents of the measured body at rest; the shovel lies in the right hand across the body as the rig rests it.", "Ausmaße des gemessenen Körpers in Ruhe; die Schaufel liegt in der rechten Hand quer zum Körper, wie das Rig sie ruhen lässt."),
    simplified: T("One rigid shell per bone; slopes across the body are steps of plates.", "Eine starre Schale je Knochen; Schrägen quer zum Körper sind Plattenstufen."),
    omitted: T("Seam lines without volume, face, fingers.", "Fugenlinien ohne Volumen, Gesicht, Finger."),
  },
);
const hundred = a.sheet(100);
detailed(hundred, 100);
hundred.decide(
  {
    essence: T("The plated worker in panels: thigh shells, greaves, boots with toe caps, abdomen, the stepped chest with two cyan vest bands and the chevron, arms with pauldron, gauntlets with band, mitts, the peaked hard hat with visor; the shovel with grip, shaft, socket and hovering blade with core.", "Der Platten-Arbeiter in Paneelen: Oberschenkelschalen, Beinschienen, Stiefel mit Zehenkappen, Bauch, die gestufte Brust mit zwei cyanfarbenen Westenbändern und dem Winkel, Arme mit Schulterstück, Stulpen mit Band, Fäustlinge, der Schutzhelm mit Schirm und Visier; die Schaufel mit Griff, Stiel, Tülle und schwebendem Blatt mit Kern."),
    proportions: T("Joints and extents of 1:50; vest bands 40 to 45 mm.", "Gelenke und Ausmaße von 1:50; Westenbänder 40 bis 45 mm."),
    simplified: T("Pauldron and upper arm are one shell; shells have one taper; boots stand without soles.", "Schulterstück und Oberarm sind eine Schale; Schalen haben eine Verjüngung; Stiefel ohne Sohlen."),
    omitted: T("Knee pads, soles, hat ridge, comm nodes, seams, shaft light.", "Knieschoner, Sohlen, Helmgrat, Funkknoten, Fugen, Stiellicht."),
  },
  {
    essence: T("The 1:100 body: one shell per limb segment, stepped chest and hat, vest bands, mitts, shovel with hovering blade.", "Der 1:100-Körper: eine Schale je Gliedsegment, gestufte Brust und Helm, Westenbänder, Fäustlinge, Schaufel mit schwebendem Blatt."),
    proportions: T("Extents of the 1:50 body.", "Ausmaße des 1:50-Körpers."),
    simplified: T("Shells with one taper each.", "Schalen mit je einer Verjüngung."),
    omitted: T("Knee pads, small lights, comm nodes.", "Knieschoner, kleine Lichter, Funkknoten."),
  },
);
const twoHundred = a.sheet(200);
small(twoHundred);
twoHundred.decide(
  {
    essence: T("A plated worker in modules: tapered limbs, boot wedges, mitts, pelvis, one trunk wedge with one cyan vest band and a magenta chest node, the raised hard hat with peak and cyan visor band; the shovel as grip, shaft and a teal blade plate.", "Ein Platten-Arbeiter in Modulen: verjüngte Glieder, Stiefelkeile, Fäustlinge, Becken, ein Rumpfkeil mit einem cyanfarbenen Westenband und magentafarbenem Brustknoten, der erhabene Schutzhelm mit Schirm und cyanfarbenem Visierband; die Schaufel als Griff, Stiel und petrolfarbene Blattplatte."),
    proportions: T("Measured joints and extents; vest band 50 mm, visor band 80 mm, shaft 40 mm so they print.", "Gemessene Gelenke und Ausmaße; Westenband 50 mm, Visierband 80 mm, Stiel 40 mm, damit sie drucken."),
    simplified: T("Abdomen, chest and neck are one wedge, boot and toe cap one wedge, two navy steps only, the blade a five-point plate.", "Bauch, Brust und Hals sind ein Keil, Stiefel und Zehenkappe ein Keil, nur zwei Marinestufen, das Blatt eine Fünfpunktplatte."),
    omitted: T("Open joints, pauldrons, second vest band, gauntlet bands, socket, blade core.", "Offene Gelenke, Schulterstücke, zweites Westenband, Stulpenbänder, Tülle, Blattkern."),
  },
  {
    essence: T("The 1:200 body: tapered octagonal limbs, boot wedges, mitts, pelvis, trunk wedge with proud band and node, hat block with visor band, shovel.", "Der 1:200-Körper: verjüngte achteckige Glieder, Stiefelkeile, Fäustlinge, Becken, Rumpfkeil mit vorstehendem Band und Knoten, Helmblock mit Visierband, Schaufel."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per module.", "Ein Körper je Modul."),
    omitted: T("Joints, small lights.", "Gelenke, kleine Lichter."),
  },
);
const fiveHundred = a.sheet(500);
tiny(fiveHundred);
fiveHundred.decide(
  {
    essence: T("A 3.5 mm navy glyph: a peaked hat block with a cyan visor band over a trunk wedge, two plates per limb, boot wedges, and the shovel as a stroke with a teal blade.", "Eine 3,5 mm große marineblaue Glyphe: ein Helmblock mit Schirm und cyanfarbenem Visierband über einem Rumpfkeil, zwei Platten je Glied, Stiefelkeile und die Schaufel als Strich mit petrolfarbenem Blatt."),
    proportions: T("Measured stature and extents; shaft 40 mm so it prints.", "Gemessene Körperhöhe und Ausmaße; Stiel 40 mm, damit er druckt."),
    simplified: T("Forearm and hand are one plate, trunk and neck one wedge.", "Unterarm und Hand sind eine Platte, Rumpf und Hals ein Keil."),
    omitted: T("Magenta, vest bands, grip, joints, hands.", "Magenta, Westenbänder, Griff, Gelenke, Hände."),
  },
  {
    essence: T("The 1:500 body: hat block with visor band, trunk wedge, pelvis, tapered limbs, boot wedges, shaft and blade.", "Der 1:500-Körper: Helmblock mit Visierband, Rumpfkeil, Becken, verjüngte Glieder, Stiefelkeile, Stiel und Blatt."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per plate of the drawing.", "Ein Körper je Platte der Zeichnung."),
    omitted: T("Everything below 0.1 m but the shaft.", "Alles unter 0,1 m außer dem Stiel."),
  },
);
const helmetSections = {
  50: [0.001,0.88,[-0.06,0.081],[-0.013,0.124],[0.068,0.128],[0.09,0.12],[0.143,0.081],[0.175,0.048]],
  100: [0.001,0.88,[-0.06,0.079],[-0.006,0.125],[0.067,0.128],[0.097,0.112],[0.15,0.071],[0.175,0.047]],
  200: [0.002,0.9,[-0.06,0.068],[0.005,0.127],[0.081,0.126],[0.132,0.094],[0.175,0.047]],
  500: [0.002,0.9,[-0.06,0.06],[0.014,0.128],[0.082,0.125],[0.175,0.044]],
} as const;
const chestSections = {
  50: [-0.026,1.36,[0.22,0.112],[0.29,0.143],[0.414,0.144],[0.471,0.116],[0.502,0.074]],
  100: [-0.026,1.36,[0.22,0.108],[0.3,0.145],[0.416,0.143],[0.479,0.106],[0.502,0.074]],
  200: [-0.026,1.35,[0.021,0.101],[0.117,0.135],[0.411,0.145],[0.457,0.125],[0.51,0.075]],
  500: [-0.026,1.36,[0.021,0.09],[0.131,0.139],[0.416,0.144],[0.511,0.066]],
} as const;
for(const sheet of a.sheets){
  panel(sheet, "hard-hat", helmetSections[sheet.scale]);
  sheet.slab("head","brim-crest","hull-lift",[4.1,6.1,6.1],[[.02,1.688],[.169,1.688],[.186,1.70],[.186,1.716],[.089,1.745],[.024,1.732]],-.09,.09,{material:"hdpe-shell"});
  panel(sheet, sheet.scale <= 100 ? "chest" : "trunk", chestSections[sheet.scale]);
}
a.write(T("Drawn and modelled by hand for the futuristic style on the rig of the asset at four scales; every part is a turned or prismatic solid on its bone, the same in the three drawings and in the body, the shovel on its own bone in the right hand.", "Von Hand für den futuristischen Stil auf dem Rig des Assets in vier Maßstäben gezeichnet und modelliert; jedes Teil ist ein Dreh- oder Prismenkörper auf seinem Knochen, in den drei Zeichnungen und im Körper derselbe, die Schaufel auf ihrem eigenen Knochen in der rechten Hand."));
