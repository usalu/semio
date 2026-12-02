/** 💡️ The street lamp, futuristic, at 1:100, 1:200 and 1:500: the light pylon of the approval set, generalised by hand per scale (panel, module, glyph).
 * @see ../🎚️futuristic-scale-rules.md
 */
import { Drawing, Model, both, box, octagon } from "./🧰️board.ts";
import type { Scale, V } from "./🧰️board.ts";

const FOLDER = "🪑️objects/street-lamp";
const MATERIALS = { "hull-deep": "galv-steel", hull: "galv-steel", "hull-lift": "aluminium-anodised", cyan: "polycarbonate", magenta: "polycarbonate", glow: "polycarbonate" };

function panel(): void {
  const d = new Drawing(FOLDER, 100);
  const shafts: readonly (readonly [number, number, number, number])[] = [[1.03, 2.5, 0.06, 0.055], [2.54, 4.0, 0.055, 0.05], [4.04, 5.5, 0.05, 0.045]];
  const cap: V[] = [[-0.05, 5.54], [0.05, 5.54], [0.09, 5.58], [0.09, 5.92], [0.05, 5.96], [-0.05, 5.96], [-0.09, 5.92], [-0.09, 5.58]];
  const beacon: V[] = [[-0.03, 5.96], [0.03, 5.96], [0.03, 5.98], [0.01, 6], [-0.01, 6], [-0.03, 5.98]];
  for (const view of ["elevation", "front"] as const) {
    d.on(view)
      .plate("foundation", "plinth", "hull-deep", 1, both([[0.25, 0], [0.25, 0.09], [0.19, 0.15]]))
      .strip("foundation", "plinth-light", "cyan", 1.2, box(-0.19, 0.03, 0.19, 0.07))
      .plate("pole", "sleeve", "hull", 2, both([[0.11, 0.15], [0.11, 0.95], [0.065, 0.995]]))
      .plate("pole", "core", "hull-deep", 2.5, box(-0.025, 0.995, 0.025, 5.56));
    shafts.forEach(([y0, y1, w0, w1], i) => d.plate("pole", `shaft-${i}`, "hull-lift", 3, [[-w0, y0], [w0, y0], [w1, y1], [-w1, y1]]));
    d.strip("pole", "shaft-light", "cyan", 3.5, box(-0.0125, 1.17, 0.0125, 5.36))
      .plate("pole", "cap", "hull-deep", 4, cap)
      .strip("pole", "beacon", "magenta", 4.2, beacon);
  }
  d.on("elevation")
    .plate("arm", "gusset", "hull", 3.8, [[0.09, 5.37], [0.49, 5.77], [0.37, 5.77], [0.09, 5.49]])
    .plate("arm", "beam", "hull-lift", 3.9, [[0.09, 5.77], [0.66, 5.77], [0.695, 5.805], [0.66, 5.84], [0.09, 5.84]])
    .plate("head", "blade", "hull-deep", 5, [[0.74, 5.775], [0.76, 5.755], [1.19, 5.755], [1.225, 5.79], [1.225, 5.805], [1.03, 5.863], [0.79, 5.863], [0.74, 5.813]])
    .strip("head", "emitter", "glow", 5.2, box(0.8, 5.74, 1.17, 5.77))
    .seam("head", "blade-fin", "magenta", 5.3, [[0.81, 5.835], [1.04, 5.835]]);
  d.on("front")
    .plate("arm", "gusset", "hull", 4.5, box(-0.03, 5.37, 0.03, 5.77))
    .plate("arm", "beam", "hull-lift", 4.6, box(-0.035, 5.77, 0.035, 5.84))
    .plate("head", "blade", "hull-deep", 5, both([[0.11, 5.755], [0.137, 5.782], [0.137, 5.82], [0.094, 5.863]]))
    .strip("head", "emitter", "glow", 5.2, box(-0.09, 5.74, 0.09, 5.77))
    .seam("head", "blade-fin", "magenta", 5.3, [[-0.075, 5.818], [0.075, 5.818]]);
  d.on("plan")
    .plate("foundation", "plinth", "hull-deep", 1, box(-0.25, -0.25, 0.25, 0.25, 0.07))
    .plate("pole", "sleeve", "hull", 2, octagon(0, 0, 0.11))
    .plate("arm", "beam", "hull-lift", 3, [[0.09, -0.035], [0.66, -0.035], [0.695, 0], [0.66, 0.035], [0.09, 0.035]])
    .plate("pole", "cap", "hull-deep", 4, octagon(0, 0, 0.09))
    .strip("pole", "beacon", "magenta", 4.2, octagon(0, 0, 0.03))
    .plate("head", "blade", "hull-deep", 5, [[0.74, -0.09], [0.787, -0.137], [1.14, -0.137], [1.225, -0.052], [1.225, 0.052], [1.14, 0.137], [0.787, 0.137], [0.74, 0.09]])
    .strip("head", "blade-fin", "magenta", 5.3, box(0.83, -0.015, 1.06, 0.015));
  d.write({
    essence: { en: "The light pylon at panel level: chamfered plinth with its cyan service strip, navy sleeve, three shaft plates on a dark core under one continuous cyan light line, faceted cap with the magenta beacon, 45° gusset, and the light blade hovering clear of the beam with the white emitter below and the magenta fin above.", de: "Der Lichtpylon auf Paneelebene: gefaster Sockel mit cyanfarbenem Wartungsstreifen, marineblaue Manschette, drei Schaftplatten auf dunklem Kern unter einer durchgehenden cyanfarbenen Lichtlinie, facettierte Kappe mit magentafarbenem Leuchtfeuer, 45°-Knagge und die Lichtklinge, die frei vor dem Balken schwebt, unten der weiße Strahler, oben die magentafarbene Finne." },
    proportions: { en: "Height 6.00 m, reach 1.225 m, plinth 0.50 m, blade width 0.274 m as measured; the shaft tapers in three straight plates from 120 to 90 mm, the open seams stay 40 mm (0.4 mm on paper).", de: "Höhe 6,00 m, Ausladung 1,225 m, Sockel 0,50 m, Klingenbreite 0,274 m wie gemessen; der Schaft verjüngt sich in drei geraden Platten von 120 auf 90 mm, die offenen Fugen bleiben 40 mm (0,4 mm auf dem Papier)." },
    simplified: { en: "The three light strips of the shaft are one light line running over the seams; the service strip, the core and the emitter are widened to 0.3–0.5 mm on paper; the beam lost its seam.", de: "Die drei Lichtstreifen des Schafts sind eine Lichtlinie, die über die Fugen läuft; Wartungsstreifen, Kern und Strahler sind auf 0,3–0,5 mm Papierbreite verbreitert; der Balken verlor seine Fuge." },
    omitted: { en: "The magenta band and the cyan seam of the sleeve, the seam of the beam, the plinth light ring and the blade seams in plan.", de: "Das magentafarbene Band und die cyanfarbene Fuge der Manschette, die Fuge des Balkens, der Sockellichtring und die Klingenfugen im Grundriss." },
  });

  const m = new Model(FOLDER, 100, MATERIALS);
  m.plan("foundation", "plinth", "hull-deep", box(-0.25, -0.25, 0.25, 0.25, 0.07), 0, 0.09, { material: "concrete" })
    .plan("foundation", "plinth-shoulder", "hull-deep", box(-0.25, -0.25, 0.25, 0.25, 0.07), 0.09, 0.15, { material: "concrete", taper: [1, 0.76] })
    .plan("foundation", "plinth-light", "cyan", box(-0.255, -0.255, 0.255, 0.255, 0.072), 0.03, 0.07)
    .plan("pole", "sleeve", "hull", octagon(0, 0, 0.11), 0.15, 0.95)
    .plan("pole", "sleeve-shoulder", "hull", octagon(0, 0, 0.11), 0.95, 0.995, { taper: [1, 0.59] })
    .plan("pole", "core", "hull-deep", octagon(0, 0, 0.03), 0.99, 5.56);
  ([[1.03, 2.5, 0.06, 0.055], [2.54, 4.0, 0.055, 0.05], [4.04, 5.5, 0.05, 0.045]] as const).forEach(([y0, y1, w0, w1], i) => m.plan("pole", `shaft-${i}`, "hull-lift", octagon(0, 0, w0), y0, y1, { taper: [1, w1 / w0] }));
  m.plan("pole", "shaft-light-ahead", "cyan", box(-0.068, -0.0125, 0.068, 0.0125), 1.17, 5.36, { taper: [1, 0.78] })
    .plan("pole", "shaft-light-across", "cyan", box(-0.0125, -0.068, 0.0125, 0.068), 1.17, 5.36, { taper: [1, 0.78] })
    .plan("pole", "cap-neck", "hull-deep", octagon(0, 0, 0.09), 5.54, 5.58, { taper: [0.556, 1] })
    .plan("pole", "cap", "hull-deep", octagon(0, 0, 0.09), 5.58, 5.92)
    .plan("pole", "cap-crown", "hull-deep", octagon(0, 0, 0.09), 5.92, 5.96, { taper: [1, 0.556] })
    .plan("pole", "beacon", "magenta", octagon(0, 0, 0.03), 5.955, 5.98)
    .plan("pole", "beacon-tip", "magenta", octagon(0, 0, 0.03), 5.98, 6, { taper: [1, 0.34] })
    .side("arm", "gusset", "hull", [[0.08, 5.37], [0.49, 5.77], [0.37, 5.77], [0.08, 5.49]], -0.03, 0.03)
    .front("arm", "beam", "hull-lift", box(-0.035, 5.77, 0.035, 5.84), 0.08, 0.66)
    .front("arm", "beam-nose", "hull-lift", box(-0.035, 5.77, 0.035, 5.84), 0.66, 0.695, { taper: [1, 0.15] })
    .plan("head", "blade", "hull-deep", [[0.74, -0.09], [0.787, -0.137], [1.14, -0.137], [1.225, -0.052], [1.225, 0.052], [1.14, 0.137], [0.787, 0.137], [0.74, 0.09]], 5.755, 5.805, { material: "aluminium-anodised" })
    .side("head", "blade-crest", "hull", [[0.74, 5.8], [1.225, 5.8], [1.03, 5.863], [0.79, 5.863], [0.74, 5.813]], -0.094, 0.094, { material: "aluminium-anodised" })
    .block("head", "emitter", "glow", [0.8, 5.74, -0.09], [1.17, 5.757, 0.09])
    .side("head", "blade-fin", "magenta", [[0.83, 5.858], [1.04, 5.858], [1.0, 5.882], [0.85, 5.882]], -0.015, 0.015);
  m.write({
    essence: { en: "The light pylon in 22 plates: octagonal plinth with a lit cyan band, navy sleeve, three tapered octagonal shaft plates on a dark core crossed by one cyan light line on four faces, faceted cap with a magenta beacon, 45° gusset under a chamfered beam, and the hovering light blade with white emitter and magenta fin.", de: "Der Lichtpylon in 22 Platten: achteckiger Sockel mit leuchtendem Cyanband, marineblaue Manschette, drei verjüngte achteckige Schaftplatten auf dunklem Kern, von einer cyanfarbenen Lichtlinie auf vier Seiten überzogen, facettierte Kappe mit magentafarbenem Leuchtfeuer, 45°-Knagge unter gefastem Balken und die schwebende Lichtklinge mit weißem Strahler und magentafarbener Finne." },
    proportions: { en: "As drawn at 1:100: 6.00 m high, reach 1.225 m, plinth 0.50 m, blade 0.274 m wide; round sections are octagons.", de: "Wie bei 1:100 gezeichnet: 6,00 m hoch, Ausladung 1,225 m, Sockel 0,50 m, Klinge 0,274 m breit; runde Querschnitte sind Achtecke." },
    simplified: { en: "One sleeve plate instead of four; the shaft lights are two crossed fins over the whole shaft, standing 20 mm proud; the blade is a chamfered slab with a stepped crest.", de: "Eine Manschettenplatte statt vier; die Schaftlichter sind zwei gekreuzte Finnen über den ganzen Schaft, 20 mm vorstehend; die Klinge ist eine gefaste Platte mit gestuftem Kamm." },
    omitted: { en: "Sleeve band and seam, cap seam, beam seam, blade seams.", de: "Manschettenband und -fuge, Kappenfuge, Balkenfuge, Klingenfugen." },
  });
}

function module(): void {
  const d = new Drawing(FOLDER, 200);
  for (const view of ["elevation", "front"] as const) {
    d.on(view)
      .plate("foundation", "plinth", "hull-deep", 1, both([[0.25, 0], [0.25, 0.09], [0.19, 0.15]]))
      .strip("foundation", "plinth-light", "cyan", 1.2, box(-0.19, 0.03, 0.19, 0.08))
      .plate("pole", "sleeve", "hull-deep", 2, both([[0.11, 0.15], [0.11, 0.94], [0.07, 0.98]]))
      .plate("pole", "shaft", "hull", 3, [[-0.07, 0.98], [0.07, 0.98], [0.05, 5.58], [-0.05, 5.58]])
      .strip("pole", "shaft-light", "cyan", 3.5, box(-0.015, 1.3, 0.015, 5.3))
      .plate("pole", "cap", "hull-deep", 4, both([[0.09, 5.58], [0.09, 5.96], [0.05, 6]]));
  }
  d.on("elevation")
    .plate("arm", "gusset", "hull", 3.8, [[0.09, 5.37], [0.49, 5.77], [0.37, 5.77], [0.09, 5.49]])
    .plate("arm", "beam", "hull", 3.9, box(0.09, 5.77, 0.66, 5.84))
    .plate("head", "blade", "hull-deep", 5, [[0.74, 5.775], [0.76, 5.755], [1.185, 5.755], [1.225, 5.795], [1.03, 5.863], [0.78, 5.863], [0.74, 5.823]])
    .strip("head", "emitter", "glow", 5.2, box(0.8, 5.735, 1.17, 5.775))
    .strip("head", "blade-fin", "magenta", 5.3, [[0.82, 5.85], [1.04, 5.85], [1.0, 5.9], [0.86, 5.9]]);
  d.on("front")
    .plate("arm", "gusset", "hull", 4.5, box(-0.03, 5.37, 0.03, 5.77))
    .plate("head", "blade", "hull-deep", 5, both([[0.097, 5.755], [0.137, 5.795], [0.137, 5.82], [0.094, 5.863]]))
    .strip("head", "emitter", "glow", 5.2, box(-0.09, 5.735, 0.09, 5.775))
    .strip("head", "blade-fin", "magenta", 5.3, box(-0.03, 5.85, 0.03, 5.9));
  d.on("plan")
    .plate("foundation", "plinth", "hull-deep", 1, box(-0.25, -0.25, 0.25, 0.25, 0.07))
    .plate("pole", "sleeve", "hull-deep", 2, octagon(0, 0, 0.11))
    .plate("arm", "beam", "hull", 3, box(0.09, -0.035, 0.66, 0.035))
    .plate("pole", "cap", "hull-deep", 4, octagon(0, 0, 0.09))
    .plate("head", "blade", "hull-deep", 5, [[0.74, -0.137], [1.14, -0.137], [1.225, -0.052], [1.225, 0.052], [1.14, 0.137], [0.74, 0.137]])
    .strip("head", "blade-fin", "magenta", 5.3, box(0.82, -0.03, 1.04, 0.03));
  d.write({
    essence: { en: "The light pylon at module level: plinth with cyan strip, dark sleeve, one tapered shaft plate with a cyan light line, dark cap, the 45° gusset and beam, and the light blade that still hovers 80 mm clear, white emitter below, magenta fin above.", de: "Der Lichtpylon auf Modulebene: Sockel mit Cyanstreifen, dunkle Manschette, eine verjüngte Schaftplatte mit cyanfarbener Lichtlinie, dunkle Kappe, die 45°-Knagge mit Balken und die Lichtklinge, die weiterhin 80 mm frei schwebt, unten der weiße Strahler, oben die magentafarbene Finne." },
    proportions: { en: "Height 6.00 m, reach 1.225 m, plinth 0.50 m, blade 0.274 m wide; shaft 140 to 100 mm (0.7 to 0.5 mm on paper).", de: "Höhe 6,00 m, Ausladung 1,225 m, Sockel 0,50 m, Klinge 0,274 m breit; Schaft 140 auf 100 mm (0,7 auf 0,5 mm auf dem Papier)." },
    simplified: { en: "Three shaft plates and their core merged into one plate; two navy steps instead of three; the fin is a filled strip of 50 mm, the emitter 40 mm, the light line 30 mm; the cap takes the beacon's height.", de: "Drei Schaftplatten samt Kern zu einer Platte verschmolzen; zwei Marinestufen statt drei; die Finne ist ein gefüllter Streifen von 50 mm, der Strahler 40 mm, die Lichtlinie 30 mm; die Kappe übernimmt die Höhe des Leuchtfeuers." },
    omitted: { en: "Open shaft seams, core, beacon, beam nose, every seam line.", de: "Offene Schaftfugen, Kern, Leuchtfeuer, Balkennase, jede Fugenlinie." },
  });

  const m = new Model(FOLDER, 200, MATERIALS);
  m.plan("foundation", "plinth", "hull-deep", box(-0.25, -0.25, 0.25, 0.25, 0.07), 0, 0.09, { material: "concrete" })
    .plan("foundation", "plinth-shoulder", "hull-deep", box(-0.25, -0.25, 0.25, 0.25, 0.07), 0.09, 0.15, { material: "concrete", taper: [1, 0.76] })
    .plan("foundation", "plinth-light", "cyan", box(-0.26, -0.26, 0.26, 0.26, 0.075), 0.03, 0.08)
    .plan("pole", "sleeve", "hull-deep", octagon(0, 0, 0.11), 0.15, 0.94)
    .plan("pole", "sleeve-shoulder", "hull-deep", octagon(0, 0, 0.11), 0.94, 0.98, { taper: [1, 0.636] })
    .plan("pole", "shaft", "hull", octagon(0, 0, 0.07), 0.98, 5.58, { taper: [1, 0.714] })
    .plan("pole", "shaft-light", "cyan", box(-0.1, -0.015, 0.1, 0.015), 1.3, 5.3, { taper: [1, 0.74] })
    .plan("pole", "cap", "hull-deep", octagon(0, 0, 0.09), 5.58, 5.96)
    .plan("pole", "cap-crown", "hull-deep", octagon(0, 0, 0.09), 5.96, 6, { taper: [1, 0.556] })
    .side("arm", "gusset", "hull", [[0.08, 5.37], [0.49, 5.77], [0.37, 5.77], [0.08, 5.49]], -0.03, 0.03)
    .block("arm", "beam", "hull", [0.08, 5.77, -0.035], [0.66, 5.84, 0.035], { material: "aluminium-anodised" })
    .plan("head", "blade", "hull-deep", [[0.74, -0.137], [1.14, -0.137], [1.225, -0.052], [1.225, 0.052], [1.14, 0.137], [0.74, 0.137]], 5.755, 5.82, { material: "aluminium-anodised" })
    .side("head", "blade-crest", "hull-deep", [[0.74, 5.815], [1.17, 5.815], [1.03, 5.863], [0.78, 5.863], [0.74, 5.823]], -0.094, 0.094, { material: "aluminium-anodised" })
    .block("head", "emitter", "glow", [0.8, 5.735, -0.09], [1.17, 5.757, 0.09])
    .side("head", "blade-fin", "magenta", [[0.82, 5.855], [1.04, 5.855], [1.0, 5.9], [0.86, 5.9]], -0.03, 0.03);
  m.write({
    essence: { en: "The light pylon in 15 plates: octagonal plinth with cyan band, dark sleeve, one tapered octagonal shaft with a cyan light fin, dark cap, 45° gusset and beam, hovering blade with white emitter and magenta fin.", de: "Der Lichtpylon in 15 Platten: achteckiger Sockel mit Cyanband, dunkle Manschette, ein verjüngter achteckiger Schaft mit cyanfarbener Lichtfinne, dunkle Kappe, 45°-Knagge und Balken, schwebende Klinge mit weißem Strahler und magentafarbener Finne." },
    proportions: { en: "As drawn at 1:200: 6.00 m high, reach 1.225 m, shaft 140 to 100 mm across the flats.", de: "Wie bei 1:200 gezeichnet: 6,00 m hoch, Ausladung 1,225 m, Schaft 140 auf 100 mm über die Flächen." },
    simplified: { en: "The shaft light is one fin through the shaft, seen from the side and the front as the light line; the blade is a slab chamfered at the nose with a stepped crest.", de: "Das Schaftlicht ist eine Finne durch den Schaft, von der Seite und von vorn als Lichtlinie sichtbar; die Klinge ist eine an der Nase gefaste Platte mit gestuftem Kamm." },
    omitted: { en: "Shaft seams and core, beacon, beam nose.", de: "Schaftfugen und Kern, Leuchtfeuer, Balkennase." },
  });
}

function glyph(): void {
  const d = new Drawing(FOLDER, 500);
  for (const view of ["elevation", "front"] as const) {
    d.on(view)
      .plate("foundation", "plinth", "hull-deep", 1, both([[0.25, 0], [0.25, 0.05], [0.15, 0.15]]))
      .plate("pole", "shaft", "hull", 3, [[-0.09, 0.15], [0.09, 0.15], [0.0625, 6], [-0.0625, 6]]);
  }
  d.on("elevation")
    .plate("arm", "beam", "hull", 2.5, box(0.06, 5.775, 0.55, 5.875))
    .plate("head", "blade", "hull-deep", 5, [[0.7, 5.775], [1.225, 5.775], [1.225, 5.81], [1.05, 5.89], [0.7, 5.89]])
    .plate("head", "emitter", "glow", 5.2, box(0.75, 5.7, 1.19, 5.775));
  d.on("front")
    .plate("head", "blade", "hull-deep", 5, both([[0.137, 5.775], [0.137, 5.81], [0.09, 5.81], [0.09, 5.89]]))
    .plate("head", "emitter", "glow", 5.2, box(-0.1, 5.7, 0.1, 5.775));
  d.on("plan")
    .plate("foundation", "plinth", "hull-deep", 1, box(-0.25, -0.25, 0.25, 0.25, 0.1))
    .plate("arm", "beam", "hull", 2.5, box(0.06, -0.0625, 0.55, 0.0625))
    .plate("pole", "shaft", "hull", 3, octagon(0, 0, 0.09))
    .plate("head", "blade", "hull-deep", 5, [[0.7, -0.137], [1.14, -0.137], [1.225, -0.052], [1.225, 0.052], [1.14, 0.137], [0.7, 0.137]]);
  d.write({
    essence: { en: "The light pylon as a glyph: a chamfered plinth, one tapered navy shaft, the beam, and the light blade hovering 0.15 m clear of it over a white emitter band, the one light of the sign.", de: "Der Lichtpylon als Zeichen: gefaster Sockel, ein verjüngter marineblauer Schaft, der Balken und die Lichtklinge, die 0,15 m frei davor schwebt, über einem weißen Strahlerband, dem einen Licht des Zeichens." },
    proportions: { en: "Height 6.00 m, reach 1.225 m, plinth 0.50 m; shaft 180 to 125 mm (0.36 to 0.25 mm on paper), blade 115 mm and emitter 75 mm thick so they print.", de: "Höhe 6,00 m, Ausladung 1,225 m, Sockel 0,50 m; Schaft 180 auf 125 mm (0,36 auf 0,25 mm auf dem Papier), Klinge 115 mm und Strahler 75 mm stark, damit sie drucken." },
    simplified: { en: "Sleeve, shaft and cap are one plate; the blade is a wedge over the emitter band; the hover gap is widened from 45 to 150 mm.", de: "Manschette, Schaft und Kappe sind eine Platte; die Klinge ist ein Keil über dem Strahlerband; der Schwebespalt ist von 45 auf 150 mm geweitet." },
    omitted: { en: "Gusset, light line, service strip, fin, beacon and every seam.", de: "Knagge, Lichtlinie, Wartungsstreifen, Finne, Leuchtfeuer und jede Fuge." },
  });

  const m = new Model(FOLDER, 500, MATERIALS);
  m.plan("foundation", "plinth", "hull-deep", box(-0.25, -0.25, 0.25, 0.25, 0.1), 0, 0.05, { material: "concrete" })
    .plan("foundation", "plinth-shoulder", "hull-deep", box(-0.25, -0.25, 0.25, 0.25, 0.1), 0.05, 0.15, { material: "concrete", taper: [1, 0.6] })
    .plan("pole", "shaft", "hull", octagon(0, 0, 0.09), 0.15, 6, { taper: [1, 0.694] })
    .block("arm", "beam", "hull", [0.06, 5.775, -0.0625], [0.55, 5.875, 0.0625], { material: "aluminium-anodised" })
    .plan("head", "blade", "hull-deep", [[0.7, -0.137], [1.14, -0.137], [1.225, -0.052], [1.225, 0.052], [1.14, 0.137], [0.7, 0.137]], 5.775, 5.81, { material: "aluminium-anodised" })
    .side("head", "blade-crest", "hull-deep", [[0.7, 5.805], [1.225, 5.805], [1.225, 5.81], [1.05, 5.89], [0.7, 5.89]], -0.09, 0.09, { material: "aluminium-anodised" })
    .block("head", "emitter", "glow", [0.75, 5.7, -0.1], [1.19, 5.78, 0.1], { role: "body" });
  m.write({
    essence: { en: "The light pylon in seven plates: plinth, one tapered octagonal shaft, beam, and the hovering wedge blade over its white emitter slab.", de: "Der Lichtpylon in sieben Platten: Sockel, ein verjüngter achteckiger Schaft, Balken und die schwebende Keilklinge über ihrer weißen Strahlerplatte." },
    proportions: { en: "As drawn at 1:500: 6.00 m high, reach 1.225 m, shaft 180 to 125 mm.", de: "Wie bei 1:500 gezeichnet: 6,00 m hoch, Ausladung 1,225 m, Schaft 180 auf 125 mm." },
    simplified: { en: "The blade is a slab chamfered at the nose in plan under a wedge crest; the emitter is a full slab under the blade.", de: "Die Klinge ist eine im Grundriss an der Nase gefaste Platte unter einem Keilkamm; der Strahler ist eine volle Platte unter der Klinge." },
    omitted: { en: "Gusset, sleeve, cap, lights of the shaft and the plinth, fin.", de: "Knagge, Manschette, Kappe, Lichter von Schaft und Sockel, Finne." },
  });
}

/** 💡️ Writes the scales asked for. */
export function streetLamp(scales: readonly Scale[]): void {
  if (scales.includes(100)) panel();
  if (scales.includes(200)) module();
  if (scales.includes(500)) glyph();
}
