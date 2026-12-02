/** 🩺️ The walking nurse, handcrafted futuristic at 1:50, 1:100, 1:200 and 1:500 (worker a): a medic in a plated tunic with a lit hem over trouser shells, chunky clogs on magenta soles, a magenta chest chevron, a hologram vitals pane on the left gauntlet, and a visor helmet that carries a white light crest where the cap sat. `sh ./🧰️run.sh ./nurse-walking.ts` writes the rendition.
 * Limbs are turned solids on their bones and trunk parts plates pushed across, drawn and modelled from the same numbers (bench of worker b), so the stride of every walking pose keeps the figure whole. Heights are floor heights.
 * @see ../🎚️futuristic-scale-rules.md
 */
import { Atelier, box, octagon } from "./🧰️bench-b.ts";
import type { Sheet, Text, V } from "./🧰️bench-b.ts";

const a = new Atelier("👤️humans/nurse-walking", { "hull-deep": "cotton-underwear", hull: "scrub-trouser", "hull-lift": "scrub-twill", holo: "cotton-underwear", visor: "skin", cyan: "scrub-twill", magenta: "scrub-twill", glow: "hair" });
const T = (en: string, de: string): Text => ({ en, de });
const tunic = { material: "scrub-twill" }, shoe = { material: "clog-eva" }, head = { material: "hair" }, skin = { material: "skin" };
const SIDES = [["l", 1], ["r", -1]] as const;
const z3 = (e: number, f: number, p: number) => [e, f, p] as const;
const HELMET: V[] = [[-0.045, 1.585], [0.09, 1.585], [0.139, 1.632], [0.139, 1.715], [0.115, 1.76], [0.068, 1.806], [-0.05, 1.806], [-0.094, 1.76], [-0.094, 1.64]];
const CHEEK: V[] = [[-0.03, 1.63], [0.1, 1.63], [0.139, 1.66], [0.139, 1.72], [0.1, 1.755], [-0.06, 1.755], [-0.085, 1.72], [-0.085, 1.66]];
const VISOR: V[] = [[0.04, 1.68], [0.144, 1.664], [0.144, 1.716], [0.122, 1.745], [0.055, 1.745]];
const CHEST: V[] = [[-0.13, 1.222], [0.112, 1.222], [0.132, 1.28], [0.132, 1.44], [0.095, 1.505], [-0.06, 1.52], [-0.12, 1.49], [-0.151, 1.43], [-0.151, 1.3]];
const SKIRT: V[] = [[-0.094, 0.842], [0.086, 0.842], [0.116, 0.872], [0.116, 1], [-0.124, 1], [-0.124, 0.872]];
const NECK: V[] = [[-0.07, 1.5], [0.05, 1.5], [0.06, 1.6], [-0.05, 1.62]];
const CLOG: V[] = [[-0.064, 0.016], [0.15, 0.016], [0.15, 0.05], [0.09, 0.097], [-0.03, 0.097], [-0.064, 0.06]];
const TOE: V[] = [[0.146, 0.016], [0.215, 0.016], [0.235, 0.034], [0.235, 0.042], [0.146, 0.058]];
const OPEN_HAND: V[] = [[-0.005, -0.035], [-0.005, 0.035], [0.06, 0.04], [0.1, 0.036], [0.172, 0.012], [0.172, -0.02], [0.1, -0.036]];
const FIST: V[] = [[-0.005, -0.035], [-0.005, 0.035], [0.05, 0.042], [0.1, 0.038], [0.115, 0.02], [0.115, -0.025], [0.09, -0.038]];
const CHEVRON: V[] = [[-0.062, 1.4], [0, 1.354], [0.062, 1.4], [0.062, 1.43], [0, 1.384], [-0.062, 1.43]];

/** ✨️ A light cut in the front view and standing proud of the chest: the body, and its three drawings. */
function chestLight(s: Sheet, outline: readonly V[], x0: number, x1: number, y0: number, y1: number, half: number): void {
  s.fore("torso", "chest-light", "magenta", outline, x0, x1, tunic);
  s.on("elevation").strip("torso", "chest-light", "magenta", 3.7, box(x0, y0, x1, y1));
  s.on("front").strip("torso", "chest-light", "magenta", 3.7, outline);
  s.on("plan").strip("torso", "chest-light", "magenta", 4.4, box(x0, -half, x1, half));
}
/** 🔷️ The companion shard hovering at the left shoulder. */
function shard(s: Sheet, r: number, y: number, tiers: boolean): void {
  const at: V = [-0.118, 0.2];
  if (tiers) s.top("torso", "companion-keel", "holo", octagon(...at, r), y - r, y, { role: "body", taper: [0.3, 1] }).top("torso", "companion-crown", "holo", octagon(...at, r), y, y + r, { role: "body", taper: [1, 0.3] });
  else s.top("torso", "companion", "holo", octagon(...at, r), y - r, y + r, { role: "body" });
  s.on("elevation").pane("torso", "companion", "holo", 7, octagon(at[0], y, r), null);
  s.on("front").pane("torso", "companion", "holo", 7, octagon(at[1], y, r), null);
  s.on("plan").pane("torso", "companion", "holo", 7, octagon(...at, r), null);
}

/** 🧍️ 1:50 (plate level) and 1:100 (panel level). */
function detailed(s: Sheet, fine: boolean): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", z3(zl, 2, 2), fine ? [[0.02, 0.096], [0.07, 0.1], [0.38, 0.072], [0.41, 0.058]] : [[0.02, 0.1], [0.41, 0.066]], { far })
      .lathe(`shank-${side}`, `knee-joint-${side}`, "hull-deep", z3(zl - 0.2, 1.8, 1.4), [[-0.035, 0.052], [0.035, 0.052]], { far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(zl + 0.1, 2.1, 1.5), fine ? [[0.035, 0.064], [0.12, 0.072], [0.33, 0.05], [0.36, 0.04]] : [[0.035, 0.07], [0.12, 0.072], [0.36, 0.044]], { far })
      .prism(`shank-${side}`, `shin-light-${side}`, "cyan", z3(zl + 0.3, 2.3, 1.7), fine ? [[0.12, 0.066], [0.12, 0.082], [0.3, 0.06], [0.3, 0.046]] : [[0.12, 0.062], [0.12, 0.084], [0.3, 0.062], [0.3, 0.042]], fine ? -0.012 : -0.015, fine ? 0.012 : 0.015)
      .slab(`foot-${side}`, `clog-${side}`, "hull-lift", z3(zl + 0.4, 2.4, 1), fine ? CLOG : [[-0.064, 0], [0.15, 0], [0.15, 0.05], [0.09, 0.097], [-0.03, 0.097], [-0.064, 0.06]], w * 0.035, w * 0.143, shoe)
      .slab(`toe-${side}`, `toe-${side}`, "hull-lift", z3(zl + 0.45, 2.5, 1.1), fine ? TOE : [[0.146, 0], [0.235, 0], [0.235, 0.042], [0.146, 0.058]], w * 0.035, w * 0.143, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", z3(za, 4, 2.4), fine ? [[0.066, 0.052], [0.3, 0.046], [0.318, 0.03]] : [[0.066, 0.052], [0.318, 0.044]], { far })
      .lathe(`arm-${side}`, `pauldron-${side}`, "hull-lift", z3(za + 0.3, 4.3, 5), fine ? [[-0.034, 0.04], [-0.01, 0.066], [0.05, 0.066], [0.08, 0.04]] : [[-0.034, 0.066], [0.08, 0.066]], { far })
      .lathe(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", z3(za + 0.1, 4.1, 2.5), fine ? [[0.016, 0.042], [0.08, 0.046], [0.225, 0.04], [0.245, 0.03]] : [[-0.03, 0.04], [0.08, 0.046], [0.245, 0.036]], { far })
      .lathe(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", z3(za + 0.2, 4.2, 2.6), fine ? [[0.1, 0.0485], [0.126, 0.0475]] : [[0.1, 0.049], [0.13, 0.0475]])
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", z3(za + 0.05, 4.05, 2.3), far ? OPEN_HAND : FIST, -0.018, 0.018, { far, ...skin });
    if (fine)
      s.prism(`shank-${side}`, `knee-pad-${side}`, "hull-lift", z3(zl + 0.2, 2.2, 1.6), [[-0.04, 0.04], [-0.025, 0.074], [0.04, 0.08], [0.06, 0.06], [0.03, 0.04]], -0.04, 0.04, { far })
        .slab(`foot-${side}`, `sole-${side}`, "magenta", z3(zl + 0.5, 2.6, 0.9), box(-0.066, 0, 0.148, 0.018), w * 0.032, w * 0.146, shoe)
        .slab(`toe-${side}`, `toe-sole-${side}`, "magenta", z3(zl + 0.55, 2.65, 0.95), box(0.146, 0, 0.229, 0.018), w * 0.032, w * 0.146, shoe)
        .lathe(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", z3(za - 0.2, 3.8, 2.2), [[-0.03, 0.035], [0.03, 0.035]], { far })
        .prism(`hand-${side}`, `thumb-${side}`, "hull", z3(za + 0.12, 4.12, 2.35), [[0.02, 0.03], [0.02, 0.052], [0.08, 0.056], [0.088, 0.034]], w > 0 ? -0.016 : 0.004, w > 0 ? -0.004 : 0.016, { far, ...skin });
  }
  s.prism("forearm-l", "vitals", "holo", z3(1.25, 4.25, 2.65), [[0.085, 0.046], [0.085, 0.066], [0.205, 0.06], [0.205, 0.04]], -0.03, 0.03, { role: "glazing" })
    .slab("pelvis", "tunic-skirt", "hull-lift", z3(3, 3, 3.5), SKIRT, -0.172, 0.172, tunic)
    .slab("pelvis", "hem-light", "cyan", z3(3.1, 3.1, 3.4), box(-0.128, 0.868, 0.12, fine ? 0.892 : 0.898), -0.176, 0.176, tunic)
    .slab("lumbar", "waist", "hull", z3(3.2, 3.2, 3.6), [[-0.118, 1.012], [0.108, 1.012], [0.112, 1.2], [-0.124, 1.2]], -0.158, 0.158, tunic)
    .slab("neck", "neck", "hull-deep", z3(3.3, 3.3, 4.6), NECK, -0.055, 0.055, head)
    .slab("torso", "chest", "hull-lift", z3(3.5, 3.5, 4), CHEST, -0.16, 0.16, tunic)
    .slab("torso", "spine-light", "cyan", z3(3.7, 3.4, 4.4), box(-0.165, 1.3, -0.149, 1.43), -0.03, 0.03, tunic)
    .slab("head", "helmet", "hull-lift", z3(4, 6, 6), HELMET, -0.05, 0.05, head)
    .slab("head", "helmet-cheeks", "hull-lift", z3(4.05, 6.05, 5.9), CHEEK, -0.082, 0.082, head)
    .slab("head", "visor", "cyan", z3(4.2, 6.2, 6.2), VISOR, -0.086, 0.086, skin)
    .slab("head", "crest", "glow", z3(4.3, 6.3, 6.3), [[-0.03, 1.8], [0.06, 1.8], [0.052, 1.816], [-0.022, 1.816]], -0.03, 0.03, head);
  if (fine)
    s.slab("lumbar", "waist-seam", "cyan", z3(3.25, 3.25, 3.55), box(-0.128, 1.2, 0.118, 1.214), -0.164, 0.164, tunic)
      .slab("torso", "breast-plate", "hull-lift", z3(3.55, 3.55, 4.1), [[0.1, 1.25], [0.146, 1.29], [0.146, 1.43], [0.105, 1.48]], -0.11, 0.11, tunic);
  chestLight(s, CHEVRON, fine ? 0.14 : 0.126, fine ? 0.154 : 0.146, 1.354, 1.43, 0.062);
  shard(s, 0.032, 1.63, fine);
}

/** 🧍️ 1:200 (module level). */
function small(s: Sheet): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", z3(zl, 2, 2), [[0.02, 0.098], [0.435, 0.066]], { far })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(zl + 0.1, 2.1, 1.5), [[0, 0.07], [0.38, 0.046]], { far })
      .slab(`foot-${side}`, `clog-${side}`, "hull-deep", z3(zl + 0.4, 2.4, 1), [[-0.064, 0], [0.15, 0], [0.15, 0.05], [0.09, 0.097], [-0.064, 0.097]], w * 0.035, w * 0.143, shoe)
      .slab(`toe-${side}`, `toe-${side}`, "hull-deep", z3(zl + 0.45, 2.5, 1.1), [[0.146, 0], [0.235, 0], [0.235, 0.04], [0.146, 0.056]], w * 0.035, w * 0.143, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", z3(za + 0.3, 4.3, 5), [[-0.03, 0.045], [-0.008, 0.066], [0.05, 0.066], [0.08, 0.05], [0.33, 0.042]], { far })
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", z3(za + 0.1, 4.1, 2.5), [[0, 0.044], [0.245, 0.036]], { far })
      .lathe(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", z3(za + 0.2, 4.2, 2.6), [[0.1, 0.0455], [0.14, 0.044]])
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", z3(za, 4, 2.3), far ? [[0, -0.035], [0, 0.035], [0.17, 0.02], [0.17, -0.03]] : [[0, -0.035], [0, 0.035], [0.115, 0.03], [0.115, -0.03]], -0.018, 0.018, { far, ...skin });
  }
  s.slab("pelvis", "tunic-skirt", "hull-deep", z3(3, 3, 3.5), SKIRT, -0.172, 0.172, tunic)
    .slab("neck", "neck", "hull-deep", z3(3.3, 3.3, 4.6), NECK, -0.055, 0.055, head)
    .slab("torso", "trunk", "hull", z3(3.5, 3.5, 4), [[-0.124, 1], [0.116, 1], [0.132, 1.28], [0.132, 1.44], [0.095, 1.505], [-0.06, 1.52], [-0.12, 1.49], [-0.151, 1.43], [-0.151, 1.3]], -0.16, 0.16, tunic)
    .slab("head", "helmet", "hull-lift", z3(4, 6, 6), [[-0.045, 1.585], [0.09, 1.585], [0.139, 1.632], [0.139, 1.715], [0.068, 1.79], [-0.05, 1.79], [-0.094, 1.75], [-0.094, 1.64]], -0.082, 0.082, head)
    .slab("head", "visor", "cyan", z3(4.2, 6.2, 6.2), box(0.045, 1.67, 0.144, 1.735), -0.087, 0.087, skin)
    .slab("head", "crest", "glow", z3(4.3, 6.3, 6.3), box(-0.04, 1.776, 0.07, 1.806), -0.04, 0.04, head);
  chestLight(s, octagon(0, 1.39, 0.03), 0.118, 0.152, 1.36, 1.42, 0.03);
  shard(s, 0.035, 1.64, false);
}

/** 🧍️ 1:500 (glyph level). */
function tiny(s: Sheet): void {
  for (const [side, w] of SIDES) {
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", z3(2, 2, 2), [[0.02, 0.098], [0.435, 0.07]])
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(2.1, 2.1, 1.5), [[0, 0.07], [0.38, 0.0625]])
      .slab(`foot-${side}`, `clog-${side}`, "hull-deep", z3(2.4, 2.4, 1), [[-0.07, 0], [0.235, 0], [0.235, 0.045], [0.1, 0.1], [-0.07, 0.1]], w * 0.03, w * 0.15, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", z3(5.1, 4.1, 2.5), [[-0.03, 0.066], [0.33, 0.058]])
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", z3(5, 4, 2.4), [[0, 0.056], [side === "l" ? 0.42 : 0.37, 0.046]]);
  }
  s.slab("pelvis", "tunic-skirt", "hull-deep", z3(3, 3, 3.5), box(-0.124, 0.842, 0.116, 1), -0.172, 0.172, tunic)
    .slab("torso", "trunk", "hull", z3(3.5, 3.5, 4), [[-0.124, 1], [0.116, 1], [0.132, 1.28], [0.132, 1.45], [0.07, 1.53], [-0.1, 1.53], [-0.151, 1.45], [-0.151, 1.3]], -0.165, 0.165, tunic)
    .slab("head", "helmet", "hull-deep", z3(4, 6, 6), [[-0.04, 1.53], [0.085, 1.53], [0.139, 1.585], [0.139, 1.745], [0.08, 1.806], [-0.04, 1.806], [-0.094, 1.75], [-0.094, 1.585]], -0.082, 0.082, head)
    .slab("head", "visor", "cyan", z3(4.2, 6.2, 6.2), box(0.03, 1.655, 0.145, 1.73), -0.087, 0.087, { ...skin, role: "body" });
}

const fifty = a.sheet(50);
detailed(fifty, true);
fifty.decide(
  {
    essence: T("A medic of plates caught in mid stride: trouser shells with open knees, knee pads and cyan shin lights, chunky pale clogs on magenta soles, a pale tunic skirt with a cyan hem light, waist ring under a lit seam, a stepped chest shell with breast plate, magenta chevron and spine light, pauldrons, gauntlets with a cyan band, a hologram vitals pane on the left gauntlet, hand wedges with thumbs, a helmet whose face is a cyan visor under a white light crest (the cap), and the companion shard at the left shoulder.", "Eine Sanitäterin aus Platten mitten im Schritt: Hosenschalen mit offenen Knien, Knieschützern und cyanfarbenen Schienbeinlichtern, klobige helle Clogs auf magentafarbenen Sohlen, ein heller Kasackschoß mit cyanfarbenem Saumlicht, Taillenring unter leuchtender Fuge, eine gestufte Brustschale mit Brustplatte, magentafarbenem Winkel und Rückenlicht, Schulterplatten, Stulpen mit cyanfarbenem Band, eine Hologramm-Vitalanzeige auf der linken Stulpe, Handkeile mit Daumen, ein Helm, dessen Gesicht ein cyanfarbenes Visier unter einem weißen Lichtkamm (der Haube) ist, und die Begleitscherbe an der linken Schulter."),
    proportions: T("1.81 m at rest, 0.51 m across the arms: the measured nurse; limbs keep the measured widths, nothing is exaggerated.", "1,81 m in Ruhe, 0,51 m über die Arme: die gemessene Pflegerin; die Glieder behalten die gemessenen Breiten, nichts ist überzeichnet."),
    simplified: T("Limbs are turned shells about their bones (circles in plan), trunk parts plates cut in the side view; the left hand is an open wedge, the right a fist, each with a thumb.", "Glieder sind um ihre Knochen gedrehte Schalen (im Grundriss Kreise), Rumpfteile in der Seitenansicht geschnittene Platten; die linke Hand ist ein offener Keil, die rechte eine Faust, jede mit Daumen."),
    omitted: T("Hair bun, face, fingers, pockets, watch, name badge.", "Haarknoten, Gesicht, Finger, Taschen, Uhr, Namensschild."),
  },
  {
    essence: T("The medic as rigid shells: tapered octagonal limb shells with knee and elbow pins, knee pads, shin lights, clogs on magenta soles, tunic skirt with a proud hem band, waist ring and lit seam, chest shell with breast plate, proud magenta chevron and spine light, octagonal pauldrons and gauntlets with a cyan band, the vitals pane, hand wedges, a two-tier helmet with a visor band and a white crest, and the companion shard of keel and crown.", "Die Sanitäterin als starre Schalen: verjüngte achteckige Gliedschalen mit Knie- und Ellbogenbolzen, Knieschützer, Schienbeinlichter, Clogs auf magentafarbenen Sohlen, Kasackschoß mit vorstehendem Saumband, Taillenring und leuchtende Fuge, Brustschale mit Brustplatte, vorstehendem magentafarbenem Winkel und Rückenlicht, achteckige Schulterplatten und Stulpen mit cyanfarbenem Band, die Vitalanzeige, Handkeile, ein zweistufiger Helm mit Visierband und weißem Kamm und die Begleitscherbe aus Kiel und Krone."),
    proportions: T("Extents of the measured body at rest; every turned shell is an octagon of the drawn width.", "Ausmaße des gemessenen Körpers in Ruhe; jede gedrehte Schale ist ein Achteck der gezeichneten Breite."),
    simplified: T("Chest, waist and skirt are chamfered in the side view only; the helmet gets its front chamfer from two tiers.", "Brust, Taille und Schoß sind nur in der Seitenansicht gefast; der Helm erhält seine Frontfase aus zwei Stufen."),
    omitted: T("Fingers, face, hair.", "Finger, Gesicht, Haare."),
  },
);
const hundred = a.sheet(100);
detailed(hundred, false);
hundred.decide(
  {
    essence: T("The medic at panel level: one shell per limb segment with open knees, cyan shin lights, pale clogs, tunic skirt with hem light, waist, chest shell with the magenta chevron and spine light, pauldrons, gauntlets with band, the vitals pane, hand wedges, visor helmet with the white crest, companion shard.", "Die Sanitäterin auf Paneelebene: je Gliedabschnitt eine Schale mit offenen Knien, cyanfarbene Schienbeinlichter, helle Clogs, Kasackschoß mit Saumlicht, Taille, Brustschale mit magentafarbenem Winkel und Rückenlicht, Schulterplatten, Stulpen mit Band, die Vitalanzeige, Handkeile, Visierhelm mit weißem Kamm, Begleitscherbe."),
    proportions: T("Measured stature and widths; lights 30 mm (0.3 mm on paper).", "Gemessene Körperhöhe und Breiten; Lichter 30 mm (0,3 mm auf dem Papier)."),
    simplified: T("Knee pad and shin are one shell, elbow pin and gauntlet one, pauldrons plain octagons; clogs stand on the ground without soles.", "Knieschützer und Schienbein sind eine Schale, Ellbogenbolzen und Stulpe eine, Schulterplatten schlichte Achtecke; die Clogs stehen ohne Sohlen auf dem Boden."),
    omitted: T("Magenta soles, thumbs, breast plate, waist seam.", "Magentafarbene Sohlen, Daumen, Brustplatte, Taillenfuge."),
  },
  {
    essence: T("The 1:100 body: one tapered octagonal shell per limb segment, knee pins, shin lights, clogs, skirt with hem band, waist, chest shell with proud chevron and spine light, pauldrons, gauntlets with band, vitals pane, hand wedges, two-tier helmet with visor band and crest, shard prism.", "Der 1:100-Körper: je Gliedabschnitt eine verjüngte achteckige Schale, Kniebolzen, Schienbeinlichter, Clogs, Schoß mit Saumband, Taille, Brustschale mit vorstehendem Winkel und Rückenlicht, Schulterplatten, Stulpen mit Band, Vitalanzeige, Handkeile, zweistufiger Helm mit Visierband und Kamm, Scherbenprisma."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per shell; the shard is one prism.", "Ein Körper je Schale; die Scherbe ist ein Prisma."),
    omitted: T("Soles, thumbs, breast plate, seams.", "Sohlen, Daumen, Brustplatte, Fugen."),
  },
);
const twoHundred = a.sheet(200);
small(twoHundred);
twoHundred.decide(
  {
    essence: T("The medic in modules: thigh, shin and clog, a dark tunic skirt, one trunk shell with a magenta chest node, arm with pauldron step, forearm with a cyan band, block hand, the raised helmet with a cyan visor band under the white crest, and the companion shard.", "Die Sanitäterin in Modulen: Oberschenkel, Schienbein und Clog, ein dunkler Kasackschoß, eine Rumpfschale mit magentafarbenem Brustknoten, Arm mit Schulterstufe, Unterarm mit cyanfarbenem Band, Blockhand, der erhabene Helm mit cyanfarbenem Visierband unter dem weißen Kamm und die Begleitscherbe."),
    proportions: T("Measured stature and widths; visor band 65 mm, crest 30 mm, chest node 60 mm, band 40 mm so they print.", "Gemessene Körperhöhe und Breiten; Visierband 65 mm, Kamm 30 mm, Brustknoten 60 mm, Band 40 mm, damit sie drucken."),
    simplified: T("Waist and chest are one shell on the chest bone, two navy steps and the helmet raised.", "Taille und Brust sind eine Schale auf dem Brustknochen, zwei Marinestufen und der Helm erhaben."),
    omitted: T("Open joints, shin lights, hem light, spine light, vitals pane.", "Offene Gelenke, Schienbeinlichter, Saumlicht, Rückenlicht, Vitalanzeige."),
  },
  {
    essence: T("The 1:200 body: tapered octagonal limbs, clog wedges, skirt block, trunk shell with proud chest node, helmet block with visor band and crest, block hands, shard prism.", "Der 1:200-Körper: verjüngte achteckige Glieder, Clogkeile, Schoßblock, Rumpfschale mit vorstehendem Brustknoten, Helmblock mit Visierband und Kamm, Blockhände, Scherbenprisma."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per module, cut in the side view.", "Ein Körper je Modul, in der Seitenansicht geschnitten."),
    omitted: T("Joints, small lights, fingers.", "Gelenke, kleine Lichter, Finger."),
  },
);
const fiveHundred = a.sheet(500);
tiny(fiveHundred);
fiveHundred.decide(
  {
    essence: T("A 3.5 mm navy glyph in stride: a dark chamfered helmet with a cyan visor band over a trunk shell, a dark skirt, two plates per leg and arm and clog wedges.", "Eine 3,5 mm große marineblaue Glyphe im Schritt: ein dunkler gefaster Helm mit cyanfarbenem Visierband über einer Rumpfschale, ein dunkler Schoß, je Bein und Arm zwei Platten und Clogkeile."),
    proportions: T("Measured stature; limbs at least 110 mm wide (0.22 mm on paper), visor band 75 mm.", "Gemessene Körperhöhe; Glieder mindestens 110 mm breit (0,22 mm auf dem Papier), Visierband 75 mm."),
    simplified: T("Forearm and hand are one plate, neck goes into helmet and trunk, far limbs take the navy of the near ones.", "Unterarm und Hand sind eine Platte, der Hals geht in Helm und Rumpf auf, ferne Glieder tragen das Marineblau der nahen."),
    omitted: T("Magenta, crest, shard, bands, hands.", "Magenta, Kamm, Scherbe, Bänder, Hände."),
  },
  {
    essence: T("The 1:500 body: helmet block with visor band, trunk shell, skirt block, tapered octagonal limbs, clog wedges.", "Der 1:500-Körper: Helmblock mit Visierband, Rumpfschale, Schoßblock, verjüngte achteckige Glieder, Clogkeile."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per plate of the drawing.", "Ein Körper je Platte der Zeichnung."),
    omitted: T("Everything below 0.1 m.", "Alles unter 0,1 m."),
  },
);
a.write(T("Drawn and modelled by hand for the futuristic style on the rig of the asset at four scales; every part is a turned or prismatic solid on its bone, the same in the three drawings and in the body, so every phase of the walk keeps the figure whole.", "Von Hand für den futuristischen Stil auf dem Rig des Assets in vier Maßstäben gezeichnet und modelliert; jedes Teil ist ein gedrehter oder prismatischer Körper auf seinem Knochen, derselbe in den drei Zeichnungen und im Körper, sodass jede Phase des Gangs die Figur ganz lässt."));
