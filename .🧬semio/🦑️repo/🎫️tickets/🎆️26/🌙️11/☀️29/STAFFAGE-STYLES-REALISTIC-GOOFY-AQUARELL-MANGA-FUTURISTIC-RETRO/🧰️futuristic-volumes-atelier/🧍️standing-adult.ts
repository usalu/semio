/** 🧍️ The standing adult, modelled futuristic: a plated exo-suit with open joints and lit seams, a faceted helmet whose face is one cyan visor, a magenta chest chevron and a companion shard hovering at the shoulder. */
import { Model, both, box, octagon } from "./🧰️board.ts";
import type { V } from "./🧰️board.ts";

export function standingAdult(): void {
  const m = new Model("👤️humans/standing-adult", { "hull-deep": "fleece-sweatshirt", hull: "fleece-sweatshirt", "hull-lift": "fleece-sweatshirt", holo: "cotton-underwear", cyan: "cotton-underwear", magenta: "cotton-underwear" });
  const leg = { material: "denim" }, shoe = { material: "canvas-sneaker" }, head = { material: "hair" }, hand = { material: "skin" };
  for (const [side, s] of [["l", 1], ["r", -1]] as const) {
    const span = (a: number, b: number): [number, number] => (s > 0 ? [a, b] : [-b, -a]);
    m.strut(`thigh-${side}`, `thigh-${side}`, "hull", [-0.003, 0.935, s * 0.0925], [-0.001, 0.52, s * 0.0875], box(-0.089, -0.0725, 0.089, 0.0725, 0.03), { ...leg, taper: [1, 0.68] })
      .strut(`thigh-${side}`, `thigh-plate-${side}`, "hull-lift", [0.06, 0.87, s * 0.094], [0.047, 0.585, s * 0.088], box(-0.028, -0.05, 0.028, 0.05, 0.018), { ...leg, taper: [1, 0.75] })
      .side(`shank-${side}`, `knee-joint-${side}`, "hull-deep", octagon(-0.002, 0.495, 0.042), s * 0.045, s * 0.13, leg)
      .side(`shank-${side}`, `shank-${side}`, "hull", [[-0.055, 0.475], [0.05, 0.475], [0.056, 0.42], [0.04, 0.11], [0.025, 0.095], [-0.045, 0.095], [-0.06, 0.11], [-0.08, 0.36], [-0.07, 0.44]], s * 0.044, s * 0.132, leg)
      .side(`shank-${side}`, `knee-${side}`, "hull-lift", [[0.022, 0.545], [0.06, 0.525], [0.066, 0.475], [0.05, 0.45], [0.022, 0.46]], s * 0.052, s * 0.124, leg)
      .block(`shank-${side}`, `shank-light-${side}`, "cyan", [-0.02, 0.16, s * 0.128], [0, 0.4, s * 0.136], leg)
      .side(`shank-${side}`, `shin-light-${side}`, "cyan", [[0.05, 0.4], [0.059, 0.4], [0.046, 0.16], [0.037, 0.16]], s * 0.077, s * 0.099, leg)
      .side(`foot-${side}`, `boot-${side}`, "hull-deep", [[-0.064, 0.012], [0.155, 0.012], [0.155, 0.04], [0.07, 0.1], [-0.05, 0.1], [-0.064, 0.085]], s * 0.037, s * 0.137, shoe)
      .block(`foot-${side}`, `sole-${side}`, "magenta", [-0.066, 0, s * 0.034], [0.15, 0.018, s * 0.14], shoe)
      .side(`toe-${side}`, `toe-${side}`, "hull-deep", [[0.145, 0.012], [0.203, 0.012], [0.213, 0.02], [0.213, 0.03], [0.145, 0.042]], s * 0.045, s * 0.13, shoe)
      .block(`toe-${side}`, `toe-sole-${side}`, "magenta", [0.146, 0, s * 0.042], [0.207, 0.016, s * 0.133], shoe)
      .bound(`arm-${side}`, `pauldron-top-${side}`, "hull-lift", "yz", octagon(0, 0, 0.062), -0.034, -0.006, { taper: [0.55, 1] })
      .bound(`arm-${side}`, `pauldron-${side}`, "hull-lift", "yz", octagon(0, 0, 0.062), -0.006, 0.052)
      .bound(`arm-${side}`, `pauldron-rim-${side}`, "hull-lift", "yz", octagon(0, 0, 0.062), 0.052, 0.08, { taper: [1, 0.55] })
      .bound(`arm-${side}`, `arm-${side}`, "hull", "yz", octagon(0, 0, 0.05), 0.066, 0.288, { taper: [1, 0.9] })
      .bound(`arm-${side}`, `arm-cuff-${side}`, "hull", "yz", octagon(0, 0, 0.045), 0.288, 0.303, { taper: [1, 0.67] })
      .bound(`forearm-${side}`, `elbow-joint-${side}`, "hull-deep", "xy", octagon(0, 0, 0.034), -0.04, 0.04)
      .bound(`forearm-${side}`, `gauntlet-cuff-${side}`, "hull-lift", "yz", octagon(0, 0, 0.05), 0.016, 0.084, { taper: [0.88, 1] })
      .bound(`forearm-${side}`, `gauntlet-${side}`, "hull-lift", "yz", octagon(0, 0, 0.05), 0.084, 0.224, { taper: [1, 0.8] })
      .bound(`forearm-${side}`, `gauntlet-wrist-${side}`, "hull-lift", "yz", octagon(0, 0, 0.04), 0.224, 0.239, { taper: [1, 0.75] })
      .bound(`forearm-${side}`, `gauntlet-light-${side}`, "cyan", "yz", octagon(0, 0, 0.052), 0.1, 0.126)
      .bound(`hand-${side}`, `hand-${side}`, "hull-deep", "xy", [[-0.012, -0.035], [-0.012, 0.035], [0.057, 0.039], [0.095, 0.036], [0.095, -0.032], [0.067, -0.038]], ...span(-0.02, 0.018), hand)
      .bound(`thumb-metacarpal-${side}`, `thumb-${side}`, "hull", "xy", [[0, -0.011], [0, 0.011], [0.093, 0.008], [0.093, -0.008]], ...span(-0.008, 0.014), hand)
      .bound(`middle-proximal-${side}`, `fingers-${side}`, "hull", "xy", [[-0.006, -0.041], [-0.006, 0.005], [0.04, 0.006], [0.04, -0.04]], ...span(-0.011, 0.017), hand)
      .bound(`middle-middle-${side}`, `fingertips-${side}`, "hull", "xy", [[0, -0.038], [0, 0.006], [0.03, 0.005], [0.046, -0.003], [0.034, -0.028], [0.012, -0.038]], ...span(-0.011, 0.017), hand)
      .bound(`index-proximal-${side}`, `index-${side}`, "hull", "xy", [[-0.002, -0.01], [-0.002, 0.01], [0.037, 0.009], [0.037, -0.009]], ...span(-0.008, 0.014), hand)
      .bound(`index-middle-${side}`, `index-tip-${side}`, "hull", "xy", [[0, -0.009], [0, 0.009], [0.034, 0.007], [0.044, 0], [0.034, -0.006]], ...span(-0.008, 0.014), hand)
      .side("head", `comm-${side}`, "magenta", octagon(-0.01, 1.6, 0.02), s * 0.07, s * 0.086, head)
      .front("torso", `chest-seam-${side}`, "cyan", [[s * 0.085, 1.19], [s * 0.093, 1.19], [s * 0.093, 1.328], [s * 0.128, 1.39], [s * 0.121, 1.395], [s * 0.085, 1.332]], 0.12, 0.131);
  }
  const helmet: V[] = [[-0.03, 1.5], [0.095, 1.5], [0.139, 1.545], [0.139, 1.63], [0.118, 1.675], [0.07, 1.719], [-0.035, 1.719], [-0.083, 1.67], [-0.083, 1.56]];
  m.front("pelvis", "pelvis", "hull-deep", both([[0.06, 0.835], [0.14, 0.9], [0.145, 0.995]]), -0.118, 0.1, leg)
    .front("pelvis", "buckle", "magenta", octagon(0, 0.962, 0.02), 0.09, 0.107, leg)
    .block("lumbar", "waist-core", "hull-deep", [-0.095, 0.985, -0.105], [0.075, 1.19, 0.105])
    .plan("lumbar", "abdomen-0", "hull", box(-0.115, -0.125, 0.1, 0.125, 0.04), 1.003, 1.075)
    .plan("lumbar", "waist-seam", "cyan", box(-0.103, -0.116, 0.086, 0.116, 0.036), 1.077, 1.088)
    .plan("lumbar", "abdomen-1", "hull", box(-0.125, -0.135, 0.105, 0.135, 0.04), 1.09, 1.162)
    .front("torso", "chest", "hull-lift", both([[0.14, 1.178], [0.155, 1.25], [0.155, 1.41], [0.125, 1.46], [0.07, 1.49]]), -0.115, 0.095)
    .front("torso", "chest-plate", "hull-lift", both([[0.105, 1.185], [0.135, 1.25], [0.135, 1.385], [0.105, 1.44], [0.05, 1.458]]), 0.09, 0.126)
    .front("torso", "chest-light", "magenta", [[-0.062, 1.372], [0, 1.326], [0.062, 1.372], [0.062, 1.397], [0, 1.351], [-0.062, 1.397]], 0.12, 0.133)
    .front("torso", "pack", "hull", box(-0.095, 1.24, 0.095, 1.43, 0.03), -0.154, -0.11)
    .block("torso", "spine-light", "cyan", [-0.16, 1.26, -0.03], [-0.15, 1.38, 0.03])
    .side("neck", "neck", "hull-deep", [[-0.055, 1.45], [0.03, 1.45], [0.055, 1.56], [-0.03, 1.56]], -0.045, 0.045, head)
    .side("head", "helmet", "hull-lift", helmet, -0.045, 0.045, head)
    .side("head", "helmet-cheek-l", "hull-lift", helmet, 0.045, 0.079, { ...head, taper: [1, 0.62] })
    .side("head", "helmet-cheek-r", "hull-lift", helmet, -0.079, -0.045, { ...head, taper: [0.62, 1] })
    .plan("head", "visor", "cyan", [[0.144, -0.047], [0.144, 0.047], [0.108, 0.084], [0.06, 0.084], [0.06, 0.068], [0.1, 0.068], [0.124, 0.04], [0.124, -0.04], [0.1, -0.068], [0.06, -0.068], [0.06, -0.084], [0.108, -0.084]], 1.59, 1.652, { material: "skin" })
    .side("head", "helmet-crest", "cyan", [[-0.035, 1.714], [0.07, 1.714], [0.066, 1.722], [-0.033, 1.722]], -0.006, 0.006, head)
    .plan("torso", "companion-crown", "holo", octagon(-0.118, 0.172, 0.032), 1.612, 1.644, { role: "body", taper: [1, 0.3] })
    .plan("torso", "companion-eye", "magenta", octagon(-0.118, 0.172, 0.034), 1.606, 1.614)
    .plan("torso", "companion-keel", "holo", octagon(-0.118, 0.172, 0.032), 1.576, 1.608, { role: "body", taper: [0.3, 1] });
  m.write({
    essence: { en: "A plated exo-suit: octagonal pauldrons, arm plates and gauntlets with a cyan band, an open hinge at elbow and knee, a V-shaped chest shell with a raised breast plate, lit seams and a magenta chevron, two abdomen rings around a dark core with a glowing waist seam, tapered thigh shells, shin plates with light strips, boots on magenta soles, a faceted helmet whose face is one wrap-around cyan visor, and a companion shard with a magenta belt hovering at the left shoulder.", de: "Ein Platten-Exoanzug: achteckige Schulterstücke, Armplatten und Stulpen mit cyanfarbenem Band, ein offenes Gelenk an Ellbogen und Knie, eine V-förmige Brustschale mit erhabener Brustplatte, beleuchteten Fugen und magentafarbenem Winkel, zwei Bauchringe um einen dunklen Kern mit leuchtender Taillenfuge, verjüngte Oberschenkelschalen, Schienbeinplatten mit Lichtstreifen, Stiefel auf magentafarbenen Sohlen, ein facettierter Helm, dessen Gesicht ein umlaufendes cyanfarbenes Visier ist, und ein Begleitsplitter mit magentafarbenem Gürtel, der an der linken Schulter schwebt." },
    proportions: { en: "Height 1.72 m, shoulder width 0.43 m over the pauldrons, head 0.22 m as drawn; limbs are octagonal prisms with straight tapers, the helmet is chamfered in all three views.", de: "Höhe 1,72 m, Schulterbreite 0,43 m über die Schulterstücke, Kopf 0,22 m wie gezeichnet; die Glieder sind achteckige Prismen mit gerader Verjüngung, der Helm ist in allen drei Ansichten gefast." },
    simplified: { en: "Each segment is one rigid shell on its bone with an open joint between; the hand is a palm, a thumb, an index of two parts and a finger block of two parts; the chest is a shell extruded front to back with a pack behind.", de: "Jedes Segment ist eine starre Schale auf seinem Knochen mit offenem Gelenk dazwischen; die Hand ist eine Handfläche, ein Daumen, ein zweiteiliger Zeigefinger und ein zweiteiliger Fingerblock; die Brust ist eine von vorn nach hinten gezogene Schale mit Rückenmodul." },
    omitted: { en: "Face, hair, ears, ring and little finger, distal phalanges, clothing folds.", de: "Gesicht, Haare, Ohren, Ring- und kleiner Finger, Endglieder, Kleiderfalten." },
  });
}
