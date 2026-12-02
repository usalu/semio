/** 💼️ The office worker carrying a laptop, handcrafted futuristic at 1:50, 1:100, 1:200 and 1:500 (worker a): a commuter in a plated long coat whose front seam is a line of cyan light, a dark belt, wide sleeve shells with lit cuffs, a scarf collar with a light ring, a visor helmet with an earpiece, and the laptop as a hologram data slate under the right arm. `sh ./🧰️run.sh ./office-worker-carrying-laptop.ts` writes the rendition.
 * Limbs are turned solids on their bones and trunk parts plates pushed across, drawn and modelled from the same numbers (bench of worker b). Heights are floor heights.
 * @see ../🎚️futuristic-scale-rules.md
 */
import { Atelier, box, octagon } from "./🧰️bench-b.ts";
import type { Sheet, Text, V } from "./🧰️bench-b.ts";

const a = new Atelier("👤️humans/office-worker-carrying-laptop", { "hull-deep": "wool-trouser", hull: "wool-coat", "hull-lift": "wool-coat", holo: "laptop-aluminium", visor: "laptop-aluminium", cyan: "wool-scarf", magenta: "cotton-shirt", glow: "wool-scarf" });
const T = (en: string, de: string): Text => ({ en, de });
const leg = { material: "wool-trouser" }, shoe = { material: "leather-shoe" }, head = { material: "hair" }, skin = { material: "skin" }, scarf = { material: "wool-scarf" }, metal = { material: "laptop-aluminium" };
const SIDES = [["l", 1], ["r", -1]] as const;
const z3 = (e: number, f: number, p: number) => [e, f, p] as const;
const HELMET: V[] = [[-0.045, 1.625], [0.092, 1.625], [0.143, 1.674], [0.143, 1.758], [0.118, 1.804], [0.07, 1.851], [-0.05, 1.851], [-0.096, 1.804], [-0.096, 1.68]];
const CHEEK: V[] = [[-0.03, 1.672], [0.102, 1.672], [0.143, 1.702], [0.143, 1.764], [0.102, 1.8], [-0.06, 1.8], [-0.087, 1.764], [-0.087, 1.702]];
const VISOR: V[] = [[0.042, 1.722], [0.148, 1.706], [0.148, 1.76], [0.125, 1.79], [0.057, 1.79]];
const CHEST: V[] = [[-0.135, 1.15], [0.148, 1.15], [0.165, 1.3], [0.165, 1.47], [0.12, 1.54], [-0.06, 1.556], [-0.125, 1.525], [-0.154, 1.46], [-0.154, 1.3]];
const SKIRT: V[] = [[-0.105, 0.568], [0.115, 0.568], [0.146, 0.6], [0.146, 1], [0.12, 1.095], [-0.128, 1.095], [-0.135, 1], [-0.135, 0.6]];
const SCARF: V[] = [[-0.1, 1.5], [0.095, 1.5], [0.1, 1.6], [-0.09, 1.62]];
const SHOE: V[] = [[-0.066, 0.016], [0.154, 0.016], [0.154, 0.05], [0.08, 0.099], [-0.04, 0.099], [-0.066, 0.07]];
const TOE: V[] = [[0.15, 0.016], [0.222, 0.016], [0.241, 0.03], [0.241, 0.038], [0.15, 0.059]];
const OPEN_HAND: V[] = [[-0.005, -0.036], [-0.005, 0.036], [0.06, 0.041], [0.105, 0.037], [0.18, 0.012], [0.18, -0.02], [0.105, -0.037]];
const FIST: V[] = [[-0.005, -0.036], [-0.005, 0.036], [0.05, 0.043], [0.1, 0.039], [0.112, 0.02], [0.112, -0.026], [0.09, -0.039]];
const SLATE: V[] = [[0.062, 0.875], [0.25, 0.875], [0.277, 0.902], [0.277, 1.185], [0.25, 1.212], [0.062, 1.212]];
const CHEVRON: V[] = [[-0.062, 1.42], [0, 1.374], [0.062, 1.42], [0.062, 1.45], [0, 1.404], [-0.062, 1.45]];

/** ✨️ A light cut in the front view and standing proud of the chest: the body, and its three drawings. */
function chestLight(s: Sheet, outline: readonly V[], x0: number, x1: number, y0: number, y1: number, half: number): void {
  s.fore("torso", "chest-light", "magenta", outline, x0, x1);
  s.on("elevation").strip("torso", "chest-light", "magenta", 3.7, box(x0, y0, x1, y1));
  s.on("front").strip("torso", "chest-light", "magenta", 3.7, outline);
  s.on("plan").strip("torso", "chest-light", "magenta", 4.4, box(x0, -half, x1, half));
}
/** 🔷️ The companion shard hovering at the left shoulder. */
function shard(s: Sheet, r: number, y: number, tiers: boolean): void {
  const at: V = [-0.12, 0.205];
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
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull-deep", z3(zl, 2, 2), [[0.02, 0.094], [0.42, 0.068]], { far, ...leg })
      .lathe(`shank-${side}`, `knee-joint-${side}`, "hull-deep", z3(zl - 0.2, 1.8, 1.4), [[-0.03, 0.054], [0.035, 0.054]], { far, ...leg })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(zl + 0.1, 2.1, 1.5), fine ? [[0.03, 0.07], [0.12, 0.074], [0.34, 0.052], [0.37, 0.042]] : [[0.03, 0.072], [0.12, 0.074], [0.37, 0.046]], { far, ...leg })
      .prism(`shank-${side}`, `shin-light-${side}`, "cyan", z3(zl + 0.3, 2.3, 1.7), fine ? [[0.07, 0.07], [0.07, 0.082], [0.33, 0.058], [0.33, 0.046]] : [[0.07, 0.064], [0.07, 0.086], [0.33, 0.062], [0.33, 0.04]], fine ? -0.008 : -0.015, fine ? 0.008 : 0.015, leg)
      .slab(`foot-${side}`, `shoe-${side}`, "hull-deep", z3(zl + 0.4, 2.4, 1), fine ? SHOE : [[-0.066, 0], [0.154, 0], [0.154, 0.05], [0.08, 0.099], [-0.04, 0.099], [-0.066, 0.07]], w * 0.036, w * 0.147, shoe)
      .slab(`toe-${side}`, `toe-${side}`, "hull-deep", z3(zl + 0.45, 2.5, 1.1), fine ? TOE : [[0.15, 0], [0.241, 0], [0.241, 0.038], [0.15, 0.059]], w * 0.036, w * 0.147, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", z3(za, 4, 2.4), fine ? [[0.066, 0.058], [0.3, 0.054], [0.326, 0.034]] : [[0.066, 0.058], [0.326, 0.05]], { far })
      .lathe(`arm-${side}`, `pauldron-${side}`, "hull-lift", z3(za + 0.3, 4.3, 5), fine ? [[-0.034, 0.044], [-0.01, 0.07], [0.05, 0.07], [0.08, 0.044]] : [[-0.034, 0.07], [0.08, 0.07]], { far })
      .lathe(`forearm-${side}`, `sleeve-${side}`, "hull-lift", z3(za + 0.1, 4.1, 2.5), fine ? [[0.016, 0.05], [0.08, 0.058], [0.2, 0.056], [0.23, 0.046]] : [[-0.03, 0.046], [0.08, 0.058], [0.23, 0.05]], { far })
      .lathe(`forearm-${side}`, `cuff-light-${side}`, "cyan", z3(za + 0.2, 4.2, 2.6), fine ? [[0.185, 0.0595], [0.21, 0.059]] : [[0.18, 0.0595], [0.21, 0.058]])
      .lathe(`forearm-${side}`, `wrist-${side}`, "hull-deep", z3(za + 0.02, 4.02, 2.45), [[0.22, 0.034], [0.266, 0.03]], { far, ...skin })
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", z3(za + 0.05, 4.05, 2.3), far ? OPEN_HAND : FIST, -0.018, 0.018, { far, ...skin });
    if (fine)
      s.slab(`foot-${side}`, `sole-${side}`, "magenta", z3(zl + 0.5, 2.6, 0.9), box(-0.068, 0, 0.152, 0.018), w * 0.033, w * 0.15, shoe)
        .slab(`toe-${side}`, `toe-sole-${side}`, "magenta", z3(zl + 0.55, 2.65, 0.95), box(0.15, 0, 0.235, 0.018), w * 0.033, w * 0.15, shoe)
        .lathe(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", z3(za - 0.2, 3.8, 2.2), [[-0.03, 0.04], [0.03, 0.04]], { far })
        .prism(`hand-${side}`, `thumb-${side}`, "hull", z3(za + 0.12, 4.12, 2.35), [[0.02, 0.03], [0.02, 0.052], [0.08, 0.056], [0.088, 0.034]], w > 0 ? -0.016 : 0.004, w > 0 ? -0.004 : 0.016, { far, ...skin });
  }
  s.slab("laptop", "slate-hinge", "hull-deep", z3(5.6, 3.9, 2.8), box(0.032, 0.865, 0.064, 1.222, 0.012), -0.183, -0.155, metal)
    .slab("laptop", "slate", "holo", z3(5.7, 3.95, 2.85), SLATE, -0.178, -0.16, { ...metal, role: "glazing" })
    .slab("pelvis", "coat-skirt", "hull", z3(3, 3, 3.5), SKIRT, -0.18, 0.18)
    .slab("pelvis", "coat-seam", "cyan", z3(3.1, 3.6, 3.4), box(0.14, 0.6, 0.156, 1.06), -0.008, 0.008)
    .slab("lumbar", "belt", "hull-deep", z3(3.2, 3.2, 3.6), box(-0.14, 1.095, 0.15, 1.15), -0.183, 0.183)
    .slab("neck", "scarf", "hull-deep", z3(3.6, 3.7, 4.6), SCARF, -0.11, 0.11, scarf)
    .slab("neck", "collar-light", "cyan", z3(3.65, 3.75, 4.5), box(-0.106, 1.545, 0.106, fine ? 1.567 : 1.575), -0.115, 0.115, scarf)
    .slab("torso", "chest", "hull-lift", z3(3.5, 3.5, 4), CHEST, -0.165, 0.165)
    .slab("torso", "spine-light", "cyan", z3(3.7, 3.4, 4.4), box(-0.168, 1.3, -0.152, 1.46), -0.03, 0.03)
    .slab("head", "helmet", "hull-lift", z3(4, 6, 6), HELMET, -0.05, 0.05, head)
    .slab("head", "helmet-cheeks", "hull-lift", z3(4.05, 6.05, 5.9), CHEEK, -0.084, 0.084, head)
    .slab("head", "visor", "cyan", z3(4.2, 6.2, 6.2), VISOR, -0.088, 0.088, skin);
  if (fine)
    s.slab("laptop", "slate-light", "cyan", z3(5.8, 3.97, 2.9), box(0.075, 1.03, 0.268, 1.05), -0.181, -0.157, metal)
      .slab("head", "earpiece", "cyan", z3(4.3, 6.3, 5.8), octagon(-0.01, 1.735, 0.022), -0.096, -0.082, head);
  chestLight(s, CHEVRON, fine ? 0.16 : 0.15, fine ? 0.176 : 0.172, 1.374, 1.45, 0.062);
  shard(s, 0.032, 1.675, fine);
}

/** 🧍️ 1:200 (module level). */
function small(s: Sheet): void {
  for (const [side, w] of SIDES) {
    const far = side === "l";
    const zl = far ? 2 : 5, za = far ? 1 : 6;
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull-deep", z3(zl, 2, 2), [[0.02, 0.094], [0.446, 0.068]], { far, ...leg })
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(zl + 0.1, 2.1, 1.5), [[0, 0.072], [0.39, 0.046]], { far, ...leg })
      .slab(`foot-${side}`, `shoe-${side}`, "hull-deep", z3(zl + 0.4, 2.4, 1), [[-0.066, 0], [0.154, 0], [0.154, 0.05], [0.08, 0.099], [-0.066, 0.099]], w * 0.036, w * 0.147, shoe)
      .slab(`toe-${side}`, `toe-${side}`, "hull-deep", z3(zl + 0.45, 2.5, 1.1), [[0.15, 0], [0.241, 0], [0.241, 0.038], [0.15, 0.059]], w * 0.036, w * 0.147, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", z3(za + 0.3, 4.3, 5), [[-0.03, 0.048], [-0.008, 0.07], [0.05, 0.07], [0.08, 0.056], [0.338, 0.05]], { far })
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", z3(za + 0.1, 4.1, 2.5), [[0, 0.056], [0.267, 0.046]], { far })
      .lathe(`forearm-${side}`, `cuff-light-${side}`, "cyan", z3(za + 0.2, 4.2, 2.6), [[0.17, 0.0535], [0.21, 0.052]])
      .prism(`hand-${side}`, `hand-${side}`, "hull-deep", z3(za, 4, 2.3), far ? [[0, -0.036], [0, 0.036], [0.18, 0.02], [0.18, -0.03]] : [[0, -0.036], [0, 0.036], [0.112, 0.03], [0.112, -0.03]], -0.018, 0.018, { far, ...skin });
  }
  s.slab("laptop", "slate", "holo", z3(5.7, 3.95, 2.85), [[0.032, 0.865], [0.237, 0.865], [0.277, 0.905], [0.277, 1.182], [0.237, 1.222], [0.032, 1.222]], -0.195, -0.145, { ...metal, role: "glazing" })
    .slab("pelvis", "coat-skirt", "hull-deep", z3(3, 3, 3.5), [[-0.095, 0.568], [0.106, 0.568], [0.146, 0.608], [0.146, 1.15], [-0.135, 1.15], [-0.135, 0.608]], -0.18, 0.18)
    .slab("neck", "scarf", "hull-deep", z3(3.6, 3.7, 4.6), SCARF, -0.11, 0.11, scarf)
    .slab("torso", "trunk", "hull", z3(3.5, 3.5, 4), CHEST, -0.165, 0.165)
    .slab("head", "helmet", "hull-lift", z3(4, 6, 6), [[-0.045, 1.625], [0.092, 1.625], [0.143, 1.674], [0.143, 1.758], [0.07, 1.851], [-0.05, 1.851], [-0.096, 1.804], [-0.096, 1.68]], -0.084, 0.084, head)
    .slab("head", "visor", "cyan", z3(4.2, 6.2, 6.2), box(0.045, 1.712, 0.148, 1.778), -0.089, 0.089, skin);
  chestLight(s, octagon(0, 1.41, 0.03), 0.15, 0.184, 1.38, 1.44, 0.03);
  shard(s, 0.035, 1.69, false);
}

/** 🧍️ 1:500 (glyph level). */
function tiny(s: Sheet): void {
  for (const [side, w] of SIDES) {
    s.lathe(`thigh-${side}`, `thigh-${side}`, "hull", z3(2, 2, 2), [[0.02, 0.094], [0.446, 0.07]], leg)
      .lathe(`shank-${side}`, `shank-${side}`, "hull", z3(2.1, 2.1, 1.5), [[0, 0.072], [0.39, 0.0625]], leg)
      .slab(`foot-${side}`, `shoe-${side}`, "hull-deep", z3(2.4, 2.4, 1), [[-0.07, 0], [0.241, 0], [0.241, 0.045], [0.1, 0.101], [-0.07, 0.101]], w * 0.03, w * 0.154, shoe)
      .lathe(`arm-${side}`, `arm-${side}`, "hull", z3(5.1, 4.1, 2.5), [[-0.03, 0.07], [0.338, 0.06]])
      .lathe(`forearm-${side}`, `forearm-${side}`, "hull", z3(5, 4, 2.4), [[0, 0.058], [side === "l" ? 0.43 : 0.37, 0.048]]);
  }
  s.slab("laptop", "slate", "visor", z3(5.7, 3.95, 2.85), [[0.032, 0.865], [0.2, 0.865], [0.277, 0.94], [0.277, 1.222], [0.032, 1.222]], -0.2, -0.075, { ...metal, role: "body" })
    .slab("pelvis", "coat-skirt", "hull-deep", z3(3, 3, 3.5), [[-0.135, 0.568], [0.146, 0.568], [0.146, 1.15], [-0.135, 1.15]], -0.18, 0.18)
    .slab("torso", "trunk", "hull", z3(3.5, 3.5, 4), [[-0.135, 1.15], [0.148, 1.15], [0.165, 1.3], [0.165, 1.49], [0.09, 1.57], [-0.1, 1.57], [-0.154, 1.49], [-0.154, 1.3]], -0.17, 0.17)
    .slab("head", "helmet", "hull-deep", z3(4, 6, 6), [[-0.04, 1.57], [0.088, 1.57], [0.143, 1.625], [0.143, 1.79], [0.082, 1.851], [-0.04, 1.851], [-0.096, 1.795], [-0.096, 1.625]], -0.084, 0.084, head)
    .slab("head", "visor", "cyan", z3(4.2, 6.2, 6.2), box(0.03, 1.695, 0.149, 1.77), -0.089, 0.089, { ...skin, role: "body" });
}

const fifty = a.sheet(50);
detailed(fifty, true);
fifty.decide(
  {
    essence: T("A commuter of plates: a long navy coat whose skirt hangs from the hip to the knee and closes on a seam of cyan light, a dark belt, a stepped chest shell with the magenta chevron and a spine light, a scarf collar ringed by light, shoulder plates on wide sleeve shells with lit cuffs over dark wrists, an open left hand and a right fist with thumbs, trouser shells with a cyan crease line, shoes on magenta soles, a helmet whose face is a cyan visor with an earpiece, the laptop as a scan-lined hologram slate on a dark hinge with one light line, carried under the right arm, and the companion shard at the left shoulder.", "Ein Pendler aus Platten: ein langer marineblauer Mantel, dessen Schoß von der Hüfte bis zum Knie hängt und an einer Naht aus cyanfarbenem Licht schließt, ein dunkler Gürtel, eine gestufte Brustschale mit magentafarbenem Winkel und Rückenlicht, ein Schalkragen mit Lichtring, Schulterplatten auf weiten Ärmelschalen mit leuchtenden Manschetten über dunklen Handgelenken, eine offene linke Hand und eine rechte Faust mit Daumen, Hosenschalen mit cyanfarbener Bügelfalte, Schuhe auf magentafarbenen Sohlen, ein Helm, dessen Gesicht ein cyanfarbenes Visier mit Ohrstück ist, der Laptop als Hologrammtafel mit Scanlinien auf dunklem Scharnier mit einer Lichtlinie, unter dem rechten Arm getragen, und die Begleitscherbe an der linken Schulter."),
    proportions: T("1.85 m tall, 0.54 m across the sleeves, slate 0.245 by 0.357 m: the measured figure and laptop; nothing is exaggerated.", "1,85 m groß, 0,54 m über die Ärmel, Tafel 0,245 mal 0,357 m: die gemessene Figur und der gemessene Laptop; nichts ist überzeichnet."),
    simplified: T("Limbs are turned shells about their bones (circles in plan); coat, belt and chest are plates cut in the side view; the coat skirt is rigid on the hip and the legs walk beneath it.", "Glieder sind um ihre Knochen gedrehte Schalen (im Grundriss Kreise); Mantel, Gürtel und Brust sind in der Seitenansicht geschnittene Platten; der Mantelschoß sitzt starr an der Hüfte und die Beine gehen darunter."),
    omitted: T("Face, hair, fingers, buttons, lapels, scarf ends, laptop logo.", "Gesicht, Haare, Finger, Knöpfe, Revers, Schalenden, Laptop-Logo."),
  },
  {
    essence: T("The commuter as rigid shells: coat skirt with a proud light seam, belt, chest shell with proud chevron and spine light, scarf block with a light ring, octagonal shoulder plates, arm and sleeve shells with cuff rings and wrist cores, hand wedges, tapered octagonal legs with knee pins and crease lights, shoes on magenta soles, a two-tier helmet with visor band and earpiece, the slate of hinge, pane and light line, and the shard of keel and crown.", "Der Pendler als starre Schalen: Mantelschoß mit vorstehender Lichtnaht, Gürtel, Brustschale mit vorstehendem Winkel und Rückenlicht, Schalblock mit Lichtring, achteckige Schulterplatten, Arm- und Ärmelschalen mit Manschettenringen und Handgelenkkernen, Handkeile, verjüngte achteckige Beine mit Kniebolzen und Faltenlichtern, Schuhe auf magentafarbenen Sohlen, ein zweistufiger Helm mit Visierband und Ohrstück, die Tafel aus Scharnier, Scheibe und Lichtlinie und die Scherbe aus Kiel und Krone."),
    proportions: T("Extents of the measured body at rest; every turned shell is an octagon of the drawn width.", "Ausmaße des gemessenen Körpers in Ruhe; jede gedrehte Schale ist ein Achteck der gezeichneten Breite."),
    simplified: T("Coat and chest are chamfered in the side view only; the helmet gets its front chamfer from two tiers.", "Mantel und Brust sind nur in der Seitenansicht gefast; der Helm erhält seine Frontfase aus zwei Stufen."),
    omitted: T("Fingers, face, hair, buttons.", "Finger, Gesicht, Haare, Knöpfe."),
  },
);
const hundred = a.sheet(100);
detailed(hundred, false);
hundred.decide(
  {
    essence: T("The commuter at panel level: coat skirt with its cyan seam, belt, chest shell with chevron and spine light, scarf collar with light ring, shoulder plates, sleeve shells with lit cuffs, hands, trouser shells with crease light, shoes, visor helmet, the hologram slate on its hinge, companion shard.", "Der Pendler auf Paneelebene: Mantelschoß mit cyanfarbener Naht, Gürtel, Brustschale mit Winkel und Rückenlicht, Schalkragen mit Lichtring, Schulterplatten, Ärmelschalen mit leuchtenden Manschetten, Hände, Hosenschalen mit Faltenlicht, Schuhe, Visierhelm, die Hologrammtafel auf ihrem Scharnier, Begleitscherbe."),
    proportions: T("Measured stature and widths; lights 30 mm (0.3 mm on paper).", "Gemessene Körperhöhe und Breiten; Lichter 30 mm (0,3 mm auf dem Papier)."),
    simplified: T("Elbow pin and sleeve are one shell, shoulder plates plain octagons, shoes stand on the ground without soles.", "Ellbogenbolzen und Ärmel sind eine Schale, Schulterplatten schlichte Achtecke, die Schuhe stehen ohne Sohlen auf dem Boden."),
    omitted: T("Magenta soles, thumbs, earpiece, light line of the slate.", "Magentafarbene Sohlen, Daumen, Ohrstück, Lichtlinie der Tafel."),
  },
  {
    essence: T("The 1:100 body: coat skirt with light seam, belt, chest shell, proud chevron, spine light, scarf with ring, shoulder plates, arm and sleeve shells with cuff rings, wrists, hand wedges, octagonal legs with knee pins and crease lights, shoes, two-tier helmet with visor band, slate with hinge, shard prism.", "Der 1:100-Körper: Mantelschoß mit Lichtnaht, Gürtel, Brustschale, vorstehender Winkel, Rückenlicht, Schal mit Ring, Schulterplatten, Arm- und Ärmelschalen mit Manschettenringen, Handgelenke, Handkeile, achteckige Beine mit Kniebolzen und Faltenlichtern, Schuhe, zweistufiger Helm mit Visierband, Tafel mit Scharnier, Scherbenprisma."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per shell; the shard is one prism.", "Ein Körper je Schale; die Scherbe ist ein Prisma."),
    omitted: T("Soles, thumbs, earpiece.", "Sohlen, Daumen, Ohrstück."),
  },
);
const twoHundred = a.sheet(200);
small(twoHundred);
twoHundred.decide(
  {
    essence: T("The commuter in modules: a dark coat skirt to the knee, one trunk shell with a magenta chest node, a dark scarf collar, arm with shoulder step, sleeve with a cyan cuff band, block hands, shin, shoe and toe, the raised helmet with a cyan visor band, the slate as one teal plate under the right arm, and the companion shard.", "Der Pendler in Modulen: ein dunkler Mantelschoß bis zum Knie, eine Rumpfschale mit magentafarbenem Brustknoten, ein dunkler Schalkragen, Arm mit Schulterstufe, Ärmel mit cyanfarbenem Manschettenband, Blockhände, Schienbein, Schuh und Zehe, der erhabene Helm mit cyanfarbenem Visierband, die Tafel als eine petrolfarbene Platte unter dem rechten Arm und die Begleitscherbe."),
    proportions: T("Measured stature and widths; visor band 66 mm, chest node 60 mm, cuff band 40 mm, slate 50 mm thick so they print.", "Gemessene Körperhöhe und Breiten; Visierband 66 mm, Brustknoten 60 mm, Manschettenband 40 mm, Tafel 50 mm stark, damit sie drucken."),
    simplified: T("Belt and skirt are one plate, two navy steps and the helmet raised, the slate has no hinge.", "Gürtel und Schoß sind eine Platte, zwei Marinestufen und der Helm erhaben, die Tafel hat kein Scharnier."),
    omitted: T("Coat seam, collar ring, spine light, crease lights, open joints.", "Mantelnaht, Kragenring, Rückenlicht, Faltenlichter, offene Gelenke."),
  },
  {
    essence: T("The 1:200 body: skirt block, trunk shell with proud chest node, scarf block, tapered octagonal limbs with cuff rings, block hands, shoe and toe wedges, helmet block with visor band, slate plate, shard prism.", "Der 1:200-Körper: Schoßblock, Rumpfschale mit vorstehendem Brustknoten, Schalblock, verjüngte achteckige Glieder mit Manschettenringen, Blockhände, Schuh- und Zehenkeile, Helmblock mit Visierband, Tafelplatte, Scherbenprisma."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per module, cut in the side view.", "Ein Körper je Modul, in der Seitenansicht geschnitten."),
    omitted: T("Joints, small lights, fingers.", "Gelenke, kleine Lichter, Finger."),
  },
);
const fiveHundred = a.sheet(500);
tiny(fiveHundred);
fiveHundred.decide(
  {
    essence: T("A 3.7 mm navy glyph: a dark chamfered helmet with a cyan visor band over a trunk shell and a dark coat skirt to the knee, arm plates, shins and shoes, and the slate as a teal plate at the right hip.", "Eine 3,7 mm große marineblaue Glyphe: ein dunkler gefaster Helm mit cyanfarbenem Visierband über einer Rumpfschale und einem dunklen Mantelschoß bis zum Knie, Armplatten, Schienbeine und Schuhe und die Tafel als petrolfarbene Platte an der rechten Hüfte."),
    proportions: T("Measured stature; limbs at least 115 mm wide (0.23 mm on paper), visor band 75 mm, slate 125 mm thick.", "Gemessene Körperhöhe; Glieder mindestens 115 mm breit (0,23 mm auf dem Papier), Visierband 75 mm, Tafel 125 mm stark."),
    simplified: T("Forearm and hand are one plate, scarf and neck go into helmet and trunk, far limbs take the navy of the near ones.", "Unterarm und Hand sind eine Platte, Schal und Hals gehen in Helm und Rumpf auf, ferne Glieder tragen das Marineblau der nahen."),
    omitted: T("Magenta, shard, cuff bands, hands.", "Magenta, Scherbe, Manschettenbänder, Hände."),
  },
  {
    essence: T("The 1:500 body: helmet block with visor band, trunk shell, skirt block, tapered octagonal limbs, shoe wedges, slate plate.", "Der 1:500-Körper: Helmblock mit Visierband, Rumpfschale, Schoßblock, verjüngte achteckige Glieder, Schuhkeile, Tafelplatte."),
    proportions: T("Extents of the measured body at rest.", "Ausmaße des gemessenen Körpers in Ruhe."),
    simplified: T("One solid per plate of the drawing.", "Ein Körper je Platte der Zeichnung."),
    omitted: T("Everything below 0.1 m.", "Alles unter 0,1 m."),
  },
);
a.write(T("Drawn and modelled by hand for the futuristic style on the rig of the asset at four scales; every part is a turned or prismatic solid on its bone, the same in the three drawings and in the body; the slate hangs on the laptop bone.", "Von Hand für den futuristischen Stil auf dem Rig des Assets in vier Maßstäben gezeichnet und modelliert; jedes Teil ist ein gedrehter oder prismatischer Körper auf seinem Knochen, derselbe in den drei Zeichnungen und im Körper; die Tafel hängt am Laptop-Knochen."));
