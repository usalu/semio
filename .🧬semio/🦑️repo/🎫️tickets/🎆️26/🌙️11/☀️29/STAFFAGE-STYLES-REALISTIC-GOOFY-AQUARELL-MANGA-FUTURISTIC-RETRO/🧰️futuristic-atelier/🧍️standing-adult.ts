/** 🧍️ The standing adult, hand-drawn futuristic: a plated exo-suit with open joints, a helmet whose face is one cyan visor, a magenta chest chevron and a small companion shard hovering at the shoulder. */
import { Drawing, both, box, flip, mirror, octagon, sides } from "./🧰️board.ts";
import type { V } from "./🧰️board.ts";

export function standingAdult(): void {
  const d = new Drawing("👤️humans/standing-adult", { body: 0.13, detail: 0.09 });
  d.on("elevation");
  arms(d, { l: 1, r: 6 }, true);
  for (const [side, far] of [["l", true], ["r", false]] as const) {
    const leg = far ? 2 : 5;
    const plate = far ? "hull-deep" : "hull", lift = far ? "hull" : "hull-lift";
    d.plate(`thigh-${side}`, `thigh-${side}`, plate, leg, [[-0.085, 0.93], [0.07, 0.93], [0.088, 0.9], [0.062, 0.535], [0.045, 0.52], [-0.05, 0.52], [-0.065, 0.535], [-0.094, 0.88]])
      .plate(`shank-${side}`, `knee-joint-${side}`, "hull-deep", leg - 0.2, box(-0.05, 0.455, 0.045, 0.535))
      .plate(`shank-${side}`, `shank-${side}`, plate, leg + 0.1, [[-0.055, 0.475], [0.05, 0.475], [0.056, 0.42], [0.04, 0.11], [0.025, 0.095], [-0.045, 0.095], [-0.06, 0.11], [-0.08, 0.36], [-0.07, 0.44]])
      .plate(`shank-${side}`, `knee-${side}`, lift, leg + 0.2, [[0.022, 0.545], [0.06, 0.525], [0.066, 0.475], [0.05, 0.45], [0.022, 0.46]])
      .strip(`shank-${side}`, `shank-light-${side}`, "cyan", leg + 0.3, [[-0.022, 0.4], [0.002, 0.4], [-0.002, 0.16], [-0.018, 0.16]])
      .plate(`foot-${side}`, `boot-${side}`, "hull-deep", leg + 0.4, [[-0.064, 0], [0.15, 0], [0.15, 0.04], [0.07, 0.1], [-0.05, 0.1], [-0.064, 0.085]])
      .strip(`foot-${side}`, `sole-${side}`, "magenta", leg + 0.5, box(-0.05, 0, 0.14, 0.018))
      .plate(`toe-${side}`, `toe-${side}`, "hull-deep", leg + 0.45, [[0.15, 0], [0.2, 0], [0.213, 0.013], [0.213, 0.03], [0.15, 0.04]]);
  }
  d.plate("pelvis", "pelvis", "hull-deep", 3, box(-0.118, 0.85, 0.1, 0.995, 0.03))
    .plate("lumbar", "abdomen-0", "hull", 3.2, [[-0.115, 1.003], [0.095, 1.003], [0.1, 1.075], [-0.12, 1.075]])
    .plate("lumbar", "abdomen-1", "hull", 3.2, [[-0.122, 1.09], [0.103, 1.09], [0.108, 1.162], [-0.128, 1.162]])
    .plate("neck", "neck", "hull-deep", 3.3, [[-0.055, 1.45], [0.03, 1.45], [0.055, 1.56], [-0.03, 1.56]])
    .plate("torso", "chest", "hull-lift", 3.5, [[-0.13, 1.178], [0.108, 1.178], [0.126, 1.23], [0.126, 1.39], [0.09, 1.455], [-0.06, 1.47], [-0.12, 1.44], [-0.154, 1.38], [-0.154, 1.25]])
    .strip("torso", "chest-light", "magenta", 3.7, [[0.086, 1.3], [0.126, 1.3], [0.126, 1.345], [0.086, 1.345]])
    .strip("torso", "spine-light", "cyan", 3.7, box(-0.154, 1.26, -0.132, 1.38))
    .seam("torso", "chest-seam", "cyan", 3.6, [[-0.1, 1.44], [-0.03, 1.36], [-0.03, 1.2]])
    .plate("head", "helmet", "hull-lift", 4, [[-0.03, 1.5], [0.095, 1.5], [0.139, 1.545], [0.139, 1.63], [0.118, 1.675], [0.07, 1.719], [-0.035, 1.719], [-0.083, 1.67], [-0.083, 1.56]])
    .strip("head", "visor", "cyan", 4.2, [[0.035, 1.598], [0.139, 1.582], [0.139, 1.632], [0.118, 1.662], [0.05, 1.662]])
    .strip("head", "comm", "magenta", 4.3, octagon(-0.01, 1.6, 0.02))
    .seam("head", "helmet-seam", "cyan", 4.1, [[-0.083, 1.63], [-0.02, 1.66], [0.02, 1.719]])
    .pane("torso", "companion", "holo", 7, octagon(-0.118, 1.61, 0.032), null)
    .strip("torso", "companion-eye", "magenta", 7.1, octagon(-0.118, 1.61, 0.011));

  d.on("front");
  const each = (name: string, bone: string, swatch: string, z: number, points: readonly V[], kind: "plate" | "strip" = "plate") => {
    d[kind](`${bone}-l`, `${name}-l`, swatch, z, points);
    d[kind](`${bone}-r`, `${name}-r`, swatch, z, mirror(points));
  };
  each("thigh", "thigh", "hull", 2, [[0.02, 0.93], [0.165, 0.93], [0.176, 0.88], [0.145, 0.535], [0.13, 0.52], [0.045, 0.52], [0.03, 0.535], [0.012, 0.8]]);
  each("knee-joint", "shank", "hull-deep", 1.8, box(0.045, 0.455, 0.13, 0.535));
  each("shank", "shank", "hull", 2.1, [[0.04, 0.475], [0.132, 0.475], [0.138, 0.4], [0.12, 0.11], [0.108, 0.095], [0.06, 0.095], [0.048, 0.11], [0.034, 0.36]]);
  each("knee", "shank", "hull-lift", 2.2, box(0.052, 0.452, 0.124, 0.54, 0.02));
  each("shank-light", "shank", "cyan", 2.3, box(0.076, 0.16, 0.098, 0.4), "strip");
  each("boot", "foot", "hull-deep", 2.4, [[0.037, 0], [0.137, 0], [0.137, 0.05], [0.115, 0.1], [0.055, 0.1], [0.037, 0.06]]);
  each("toe", "toe", "hull-deep", 2.5, box(0.045, 0, 0.13, 0.042, [0, 0, 0.012, 0.012]));
  each("sole", "toe", "magenta", 2.6, box(0.06, 0, 0.115, 0.018), "strip");
  d.plate("pelvis", "pelvis", "hull-deep", 1, both([[0.06, 0.835], [0.14, 0.9], [0.145, 0.995]]))
    .strip("pelvis", "buckle", "magenta", 3.4, octagon(0, 0.962, 0.02))
    .plate("lumbar", "abdomen-0", "hull", 3, both([[0.122, 1.003], [0.125, 1.075]]))
    .plate("lumbar", "abdomen-1", "hull", 3, both([[0.132, 1.09], [0.135, 1.162]]))
    .plate("neck", "neck", "hull-deep", 3.1, box(-0.045, 1.45, 0.045, 1.56))
    .plate("torso", "chest", "hull-lift", 3.5, both([[0.14, 1.178], [0.155, 1.25], [0.155, 1.41], [0.125, 1.46], [0.07, 1.49]]))
    .strip("torso", "chest-light", "magenta", 3.7, [[-0.062, 1.372], [0, 1.326], [0.062, 1.372], [0.062, 1.397], [0, 1.351], [-0.062, 1.397]])
    .seam("torso", "chest-seam-l", "cyan", 3.6, [[0.125, 1.393], [0.085, 1.33], [0.085, 1.19]])
    .seam("torso", "chest-seam-r", "cyan", 3.6, [[-0.125, 1.393], [-0.085, 1.33], [-0.085, 1.19]])
    .plate("head", "helmet", "hull-lift", 6, both([[0.045, 1.5], [0.079, 1.55], [0.079, 1.66], [0.045, 1.719]]))
    .strip("head", "visor", "cyan", 6.2, both([[0, 1.572], [0.079, 1.596], [0.079, 1.636], [0.058, 1.662]]))
    .seam("head", "helmet-seam", "cyan", 6.1, [[0, 1.662], [0, 1.719]])
    .pane("torso", "companion", "holo", 7, octagon(0.172, 1.61, 0.032), null)
    .strip("torso", "companion-eye", "magenta", 7.1, octagon(0.172, 1.61, 0.011));
  arms(d, { l: 4, r: 4 }, false);

  d.on("plan");
  const pair = (name: string, bone: string, swatch: string, z: number, points: readonly V[], kind: "plate" | "strip" = "plate") => {
    d[kind](`${bone}-l`, `${name}-l`, swatch, z, points);
    d[kind](`${bone}-r`, `${name}-r`, swatch, z, flip(points));
  };
  pair("boot", "foot", "hull-deep", 1, [[-0.064, 0.05], [-0.05, 0.037], [0.15, 0.037], [0.15, 0.135], [-0.05, 0.135], [-0.064, 0.12]]);
  pair("toe", "toe", "hull-deep", 1.1, [[0.15, 0.04], [0.195, 0.04], [0.213, 0.058], [0.213, 0.115], [0.195, 0.132], [0.15, 0.132]]);
  pair("sole", "toe", "magenta", 1.2, box(0.183, 0.064, 0.201, 0.108), "strip");
  pair("shank", "shank", "hull", 1.5, box(-0.056, 0.034, 0.05, 0.138, 0.02));
  pair("thigh", "thigh", "hull", 2, box(-0.094, 0.012, 0.073, 0.176, 0.03));
  arms(d, { l: 2.4, r: 2.4 }, false, 5);
  d.plate("pelvis", "pelvis", "hull-deep", 3.5, sides([[0.1, 0.1], [0.06, 0.145], [-0.09, 0.145], [-0.118, 0.11]]))
    .plate("torso", "chest", "hull-lift", 4, sides([[0.126, 0.1], [0.09, 0.155], [-0.11, 0.155], [-0.154, 0.11]]))
    .plate("torso", "pack", "hull", 4.2, sides([[-0.085, 0.095], [-0.154, 0.095]]))
    .strip("torso", "spine-light", "cyan", 4.4, box(-0.15, -0.03, -0.128, 0.03))
    .strip("torso", "chest-light", "magenta", 4.4, box(0.098, -0.05, 0.12, 0.05))
    .plate("neck", "neck", "hull-deep", 4.6, box(-0.055, -0.05, 0.055, 0.05, 0.02));
  d.plate("head", "helmet", "hull-lift", 6, sides([[0.139, 0.045], [0.105, 0.079], [-0.04, 0.079], [-0.083, 0.04]]))
    .strip("head", "visor", "cyan", 6.2, [[0.139, -0.045], [0.139, 0.045], [0.105, 0.079], [0.085, 0.079], [0.112, 0.04], [0.112, -0.04], [0.085, -0.079], [0.105, -0.079]])
    .seam("head", "helmet-seam", "cyan", 6.1, [[-0.083, 0], [0.105, 0]])
    .pane("torso", "companion", "holo", 7, octagon(-0.118, 0.172, 0.032), null)
    .strip("torso", "companion-eye", "magenta", 7.1, octagon(-0.118, 0.172, 0.011));
  d.write(
    {
      essence: { en: "A figure in a plated exo-suit: navy plates with open joints that show the dark under-suit, pauldrons, gauntlets with a cyan light band and greaves with a cyan light line, a magenta chest chevron and magenta soles, a helmet whose whole face is one cyan visor, and a small companion shard hovering at the left shoulder.", de: "Eine Figur im Platten-Exoanzug: marineblaue Platten mit offenen Gelenken, die den dunklen Unteranzug zeigen, Schulterstücke, Stulpen mit cyanfarbenem Lichtband und Beinschienen mit cyanfarbener Lichtlinie, ein magentafarbener Brustwinkel und magentafarbene Sohlen, ein Helm, dessen ganzes Gesicht ein cyanfarbenes Visier ist, und eine kleine Begleitscherbe, die an der linken Schulter schwebt." },
      proportions: { en: "Stature 1.72 m, shoulder width 0.44 m over the pauldrons, hip, knee and ankle heights and the joint positions are the measured ones, so every pose still moves on the same pivots; every edge is straight and every corner a 45° chamfer.", de: "Körperhöhe 1,72 m, Schulterbreite 0,44 m über die Schulterstücke, Hüft-, Knie- und Knöchelhöhe und die Gelenklagen sind die gemessenen, sodass jede Pose um dieselben Drehpunkte bewegt; jede Kante ist gerade und jede Ecke eine 45°-Fase." },
      simplified: { en: "Face, hair and ears are one helmet with a visor; hooded sweatshirt and jeans are suit plates; each hand is a palm, a thumb, an index finger and one block for the other three fingers, each finger in two parts, so pointing still points and a relaxed hand still curls; shoe and toe are a boot with a toe cap.", de: "Gesicht, Haar und Ohren sind ein Helm mit Visier; Kapuzensweatshirt und Jeans sind Anzugplatten; jede Hand ist Handfläche, Daumen, Zeigefinger und ein Block für die übrigen drei Finger, jeder Finger zweiteilig, sodass Zeigen weiterhin zeigt und eine entspannte Hand sich weiterhin krümmt; Schuh und Zehe sind ein Stiefel mit Zehenkappe." },
      omitted: { en: "The last finger joints (distal phalanges carry no shape), ring and little finger as bones of their own, facial features, folds, seams of clothing, laces.", de: "Die letzten Fingergelenke (Endglieder tragen keine Form), Ring- und Kleinfinger als eigene Knochen, Gesichtszüge, Falten, Kleidernähte, Schnürsenkel." },
    },
    { en: "Drawn by hand for the futuristic style on the rig of the asset; arms and hands are solids on arm, forearm, hand, the thumb, index and middle finger bones so they turn rightly in every view; legs are bound to thigh, shank, foot and toe of each side, the trunk to pelvis, lumbar, torso, neck and head.", de: "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet; Arme und Hände sind Körper auf Oberarm, Unterarm, Hand, Daumen-, Zeige- und Mittelfingerknochen, damit sie in jeder Ansicht richtig drehen; die Beine hängen an Oberschenkel, Unterschenkel, Fuß und Zehe jeder Seite, der Rumpf an Becken, Lende, Brustkorb, Hals und Kopf." },
  );
}

/** 💪️ Both arms as solids on their bones, the same in every view so every pose carries them: pauldron, upper arm, elbow, gauntlet with a light band (revolved about the bone) and palm, thumb, a two-part index and a two-part finger block (swept across the hand). `depth` darkens the arm behind the body in the side elevation. */
function arms(d: Drawing, z: { readonly l: number; readonly r: number }, depth: boolean, pauldron?: number): void {
  for (const side of ["l", "r"] as const) {
    const far = depth && side === "l";
    const plate = far ? "hull-deep" : "hull", lift = far ? "hull" : "hull-lift";
    const sign = side === "l" ? 1 : -1;
    const about = (bone: string) => ({ kind: "revolved", axisBone: bone, axis: "u", axisX: 0, axisZ: 0, mirror: true });
    const across = (z0: number, z1: number) => ({ kind: "extruded", sweep: "w", z0: Math.min(sign * z0, sign * z1), z1: Math.max(sign * z0, sign * z1) });
    const at = z[side];
    d.solid(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", at - 0.2, [[-0.03, 0], [-0.03, 0.034], [0.034, 0.034], [0.034, 0]], about(`forearm-${side}`))
      .solid(`arm-${side}`, `arm-${side}`, plate, at, [[0.068, 0], [0.068, 0.05], [0.288, 0.045], [0.303, 0.03], [0.303, 0]], about(`arm-${side}`))
      .solid(`thumb-metacarpal-${side}`, `thumb-${side}`, plate, at + 0.12, [[0, -0.011], [0, 0.011], [0.093, 0.008], [0.093, -0.008]], across(0.137, 0.159))
      .solid(`middle-proximal-${side}`, `fingers-${side}`, plate, at + 0.13, [[-0.006, -0.041], [-0.006, 0.005], [0.04, 0.006], [0.04, -0.04]], across(0.138, 0.166))
      .solid(`middle-middle-${side}`, `fingertips-${side}`, plate, at + 0.125, [[0, -0.038], [0, 0.006], [0.03, 0.005], [0.046, -0.003], [0.034, -0.028], [0.012, -0.038]], across(0.138, 0.166))
      .solid(`index-proximal-${side}`, `index-${side}`, plate, at + 0.14, [[-0.002, -0.01], [-0.002, 0.01], [0.037, 0.009], [0.037, -0.009]], across(0.141, 0.163))
      .solid(`index-middle-${side}`, `index-tip-${side}`, plate, at + 0.135, [[0, -0.009], [0, 0.009], [0.034, 0.007], [0.044, 0], [0.034, -0.006]], across(0.141, 0.163))
      .solid(`hand-${side}`, `hand-${side}`, "hull-deep", at + 0.15, [[-0.005, -0.035], [-0.005, 0.035], [0.057, 0.039], [0.095, 0.036], [0.095, -0.032], [0.067, -0.038]], across(0.133, 0.171))
      .solid(`forearm-${side}`, `gauntlet-${side}`, lift, at + 0.1, [[0.016, 0], [0.016, 0.044], [0.084, 0.05], [0.224, 0.04], [0.239, 0.03], [0.239, 0]], about(`forearm-${side}`))
      .solid(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", at + 0.2, [[0.1, 0], [0.1, 0.0485], [0.126, 0.047], [0.126, 0]], about(`forearm-${side}`), "detail")
      .solid(`arm-${side}`, `pauldron-${side}`, lift, pauldron ?? at + 0.3, [[-0.034, 0], [-0.034, 0.034], [-0.006, 0.062], [0.052, 0.062], [0.08, 0.034], [0.08, 0]], about(`arm-${side}`));
  }
}
