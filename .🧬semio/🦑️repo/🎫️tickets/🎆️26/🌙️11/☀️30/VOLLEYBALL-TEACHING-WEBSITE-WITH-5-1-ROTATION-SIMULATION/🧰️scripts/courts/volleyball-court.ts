/** 🏐️ Generator of the handcrafted staffage asset `volleyball-court`: the FIVB indoor playing area of 31 x 19 m with the 18 x 9 m court on an area-elastic synthetic sports floor.
 *
 * `repo tools exec bun -- <this file> [--save]` writes the asset to the ticket's generated folder, with `--save` to the catalog. Every dimension below is designed by hand from the FIVB rules; the script only converts frames and writes JSON.
 *
 * @see https://www.fivb.com/volleyball/the-game/official-volleyball-rules/
 * @see ./lib.ts */
import { EXPORTS, anchor, box, layer, pens, planRect, plate, poly, r, representation, ring, save, t, volume, type Json, type Rect, type Text } from "./lib.ts";

const HALF_X = 15.5;
const HALF_Z = 9.5;
const PVC = 0.007;
const PLY = 0.018;
const FOAM = 0.015;
const DEPTH = PVC + PLY + FOAM;
const PAINT = 0.0003;
const SOCKET_Z = 5.5;
const SOCKET_R = 0.07;
const O = { bone: "floor", x: -HALF_X, y: -DEPTH / 2 };
const TONE = { court: 0.62, free: 0.4, line: 0.97, ply: 0.76, foam: 0.55, brass: 0.5 };
const Y = { top: 0, pvc: -PVC, ply: -PVC - PLY, base: -DEPTH };

const boundary: Rect[] = [
  { id: "side-line-left", x0: -9, x1: 9, z0: 4.45, z1: 4.5 },
  { id: "side-line-right", x0: -9, x1: 9, z0: -4.5, z1: -4.45 },
  { id: "end-line-a", x0: 8.95, x1: 9, z0: -4.45, z1: 4.45 },
  { id: "end-line-b", x0: -9, x1: -8.95, z0: -4.45, z1: 4.45 },
];
const inner: Rect[] = [
  { id: "centre-line", x0: -0.025, x1: 0.025, z0: -4.45, z1: 4.45 },
  { id: "attack-line-a", x0: 2.95, x1: 3, z0: -4.45, z1: 4.45 },
  { id: "attack-line-b", x0: -3, x1: -2.95, z0: -4.45, z1: 4.45 },
];
const SIDES = [["a", 1], ["b", -1]] as const;
const HANDS = [["left", 1], ["right", -1]] as const;
const span = (sign: number, a: number, b: number): [number, number] => (sign > 0 ? [a, b] : [-b, -a]);
const extensionFirst: Rect[] = SIDES.flatMap(([side, sx]) => HANDS.map(([hand, sz]) => ({ id: `attack-extension-${side}-${hand}`, x0: span(sx, 2.95, 3)[0], x1: span(sx, 2.95, 3)[1], z0: span(sz, 4.7, 4.85)[0], z1: span(sz, 4.7, 4.85)[1] })));
const extension: Rect[] = SIDES.flatMap(([side, sx]) => HANDS.flatMap(([hand, sz]) => [0, 1, 2, 3, 4].map((k) => ({ id: `attack-extension-${side}-${hand}-${k + 1}`, x0: span(sx, 2.95, 3)[0], x1: span(sx, 2.95, 3)[1], z0: span(sz, 4.7 + 0.35 * k, 4.85 + 0.35 * k)[0], z1: span(sz, 4.7 + 0.35 * k, 4.85 + 0.35 * k)[1] }))));
const service: Rect[] = SIDES.flatMap(([side, sx]) => HANDS.map(([hand, sz]) => ({ id: `service-mark-${side}-${hand}`, x0: span(sx, 9.2, 9.35)[0], x1: span(sx, 9.2, 9.35)[1], z0: span(sz, 4.45, 4.5)[0], z1: span(sz, 4.45, 4.5)[1] })));
const COACH = 17;
const coachFirst: Rect[] = SIDES.map(([side, sx]) => ({ id: `coach-line-${side}`, x0: span(sx, 3.2, 3.35)[0], x1: span(sx, 3.2, 3.35)[1], z0: -6.25, z1: -6.2 }));
const coach: Rect[] = SIDES.flatMap(([side, sx]) => Array.from({ length: COACH }, (_, k) => ({ id: `coach-line-${side}-${k + 1}`, x0: span(sx, 3.2 + 0.35 * k, 3.35 + 0.35 * k)[0], x1: span(sx, 3.2 + 0.35 * k, 3.35 + 0.35 * k)[1], z0: -6.25, z1: -6.2 })));

const area = (rects: Rect[]): number => rects.reduce((sum, q) => sum + (q.x1 - q.x0) * (q.z1 - q.z0), 0);
const COURT_AREA = 162;
const FREE_AREA = 4 * HALF_X * HALF_Z - COURT_AREA;
const LINE_AREA = area([...boundary, ...inner, ...extension, ...service, ...coach]);
const DENSITY = { pvc: 657, ply: 680, foam: 120, paint: 1300, brass: 8500 };
const FLOOR_KG = r(4 * HALF_X * HALF_Z * (PVC * DENSITY.pvc + PLY * DENSITY.ply + FOAM * DENSITY.foam) + LINE_AREA * PAINT * DENSITY.paint + 2 * Math.PI * SOCKET_R ** 2 * 0.003 * DENSITY.brass, 1);

const line = (q: Rect, extra: Json = {}): Json => box(O, q.id, "line-paint", "detail", TONE.line, [q.x0, q.x1], [Y.top, PAINT], [q.z0, q.z1], { sheet: true, ...extra });
const repeated = (q: Rect, count: number, step: [number, number, number]): Json => line(q, { repeat: { count, translation: step } });
const dashes = (): Json[] => [
  ...extensionFirst.map((q) => repeated(q, 5, [0, 0, q.z0 > 0 ? 0.35 : -0.35])),
  ...service.map((q) => line(q)),
];
const coachDashes = (): Json[] => coachFirst.map((q) => repeated(q, COACH, [q.x0 > 0 ? 0.35 : -0.35, 0, 0]));
const socket = (hand: string, sz: number): Json => ({
  id: `socket-cover-${hand}`, kind: "revolve", bone: "floor", material: "brass-cover", role: "detail", tone: TONE.brass, sheet: true,
  profile: [[-0.002, 0], [-0.002, SOCKET_R], [0.001, SOCKET_R], [0.001, 0]], axis: [0, 1, 0], origin: [HALF_X, r(-O.y, 5), sz * SOCKET_Z],
});
const courtRing = ring(-9, 9, -4.5, 4.5);
const fullRing = ring(-HALF_X, HALF_X, -HALF_Z, HALF_Z);
const SIDE_FACES = ["-u", "+u", "-v", "-w", "+w"];
const thermalOf = (solids: Json[], region: (id: string) => string, layerOf: (id: string) => string | null = () => null): Json[] =>
  solids.map((solid) => ({ id: `th-${solid.id}`, of: solid.id, region: region(String(solid.id)), ...(layerOf(String(solid.id)) === null ? {} : { layer: layerOf(String(solid.id)) }), ...(String(solid.id).startsWith("socket") || solid.material === "line-paint" ? { sectionFaces: ["-v"] } : { sectionFaces: SIDE_FACES }) }));
const regionOf = (id: string): string => (id.startsWith("court") || id.startsWith("side-line") || id.startsWith("end-line") || id.startsWith("centre-line") || /^attack-line-[ab]$/.test(id) ? "court-surface" : "free-zone-surface");
const mass = (across: number, up: number): Json => ({ id: "mass-floor", kind: "ellipsoid", bone: "floor", material: "plywood-birch", role: "detail", tone: 0.3, radii: [across, up, across], transform: { translation: [HALF_X, 0, 0] }, member: "floor", part: "mass" });

const volumes: Record<string, Json> = {};
const representations: Record<string, Json> = {};
const floorTitle = (en: string, de: string): Text => t(en, de);

{
  const body = [
    box(O, "court-foam", "pu-foam-elastic", "body", TONE.foam, [-9, 9], [Y.base, Y.ply], [-4.5, 4.5], { sheet: true }),
    box(O, "court-plywood", "plywood-birch", "body", TONE.ply, [-9, 9], [Y.ply, Y.pvc], [-4.5, 4.5], { sheet: true }),
    box(O, "court-surface", "pvc-court", "body", TONE.court, [-9, 9], [Y.pvc, Y.top], [-4.5, 4.5], { sheet: true }),
    plate(O, "free-zone-foam", "pu-foam-elastic", "body", TONE.foam, fullRing, [courtRing], [Y.base, Y.ply], { sheet: true }),
    plate(O, "free-zone-plywood", "plywood-birch", "body", TONE.ply, fullRing, [courtRing], [Y.ply, Y.pvc], { sheet: true }),
    plate(O, "free-zone-surface", "pvc-free-zone", "body", TONE.free, fullRing, [courtRing], [Y.pvc, Y.top], { sheet: true }),
    ...[...boundary, ...inner].map((q) => line(q)),
    ...dashes(),
    ...coachDashes(),
    socket("left", 1),
    socket("right", -1),
  ];
  const layerOf = (id: string): string | null => (id.endsWith("-foam") ? "elastic-foam" : id.endsWith("-plywood") ? "load-distribution" : id.endsWith("-surface") ? "sports-surface" : null);
  volumes["50"] = volume("50", body, thermalOf(body, regionOf, layerOf), [
    { id: "m-floor", of: "free-zone-plywood", member: "floor", part: "member" },
    mass(0.01, 0.008),
  ], [
    t("Body, authored for 10 mm: the build-up in its three real layers, 15 mm elastic foam, 18 mm plywood and 7 mm PVC surface, each split at the court boundary into the 18 x 9 m court and the free zone around it, so the two colours and their thermal shells are separate solids; every line is a 0.3 mm paint sheet 50 mm wide, the broken attack-line extensions (5 x 150 mm) and the coach restriction lines (17 x 150 mm) are repeated dashes, the four service marks single sheets, the two brass covers of the post sleeves 140 mm discs 1 mm proud of the floor.", "Körper, für 10 mm gebaut: der Aufbau in seinen drei echten Schichten, 15 mm Elastikschaum, 18 mm Sperrholz und 7 mm PVC-Belag, jede an der Feldgrenze in das Feld 18 x 9 m und die Freizone darum geteilt, sodass die zwei Farben und ihre thermischen Schalen eigene Körper sind; jede Linie ist ein 0,3 mm dickes, 50 mm breites Farbblatt, die unterbrochenen Verlängerungen der Angriffslinien (5 x 150 mm) und die Coachlinien (17 x 150 mm) sind wiederholte Striche, die vier Aufschlagmarken einzelne Blätter, die zwei Messingdeckel der Pfostenhülsen 140-mm-Scheiben, 1 mm über dem Boden."),
    t("Thermal: both surface regions are nested shells of their three layers, innermost first; lines and covers count to the surface they lie on. Structure: the plywood plate of the free zone is the member of the floor bone, the mass sits at the centre.", "Thermisch: beide Flächenregionen sind geschachtelte Schalen ihrer drei Schichten, die innerste zuerst; Linien und Deckel zählen zur Fläche, auf der sie liegen. Tragwerk: die Sperrholzplatte der Freizone ist das Bauteil des Bodenknochens, die Masse sitzt in der Mitte."),
  ]);
  const band = (id: string, y0: number, y1: number, tone: number, material: string, layerRegions: string[]): Json => poly(id, "floor", "body", 2, true, tone, [[0, y0 - O.y], [2 * HALF_X, y0 - O.y], [2 * HALF_X, y1 - O.y], [0, y1 - O.y]], true, { regions: layerRegions, material, penMm: 0.13 });
  const frontBand = (id: string, y0: number, y1: number, tone: number, material: string): Json => poly(id, "floor", "body", 2, true, tone, [[-HALF_Z, y0], [HALF_Z, y0], [HALF_Z, y1], [-HALF_Z, y1]], true, { regions: ["free-zone-surface", "court-surface"], material, penMm: 0.13 });
  representations["50"] = representation("50", pens(0.25, 0.13, 0.1, 0.5), {
    elevation: [
      band("free-zone-foam", Y.base, Y.ply, TONE.foam, "pu-foam-elastic", ["free-zone-surface", "court-surface"]),
      band("free-zone-plywood", Y.ply, Y.pvc, TONE.ply, "plywood-birch", ["free-zone-surface", "court-surface"]),
      band("free-zone-surface", Y.pvc, Y.top, TONE.free, "pvc-free-zone", ["free-zone-surface", "court-surface"]),
      poly("screed", "floor", "ground", 0.1, false, 0.5, [[-1, Y.base - O.y], [2 * HALF_X + 1, Y.base - O.y]], false),
    ],
    front: [
      frontBand("free-zone-foam", Y.base, Y.ply, TONE.foam, "pu-foam-elastic"),
      frontBand("free-zone-plywood", Y.ply, Y.pvc, TONE.ply, "plywood-birch"),
      frontBand("free-zone-surface", Y.pvc, Y.top, TONE.free, "pvc-free-zone"),
      poly("screed", "floor", "ground", 0.1, false, 0.5, [[-HALF_Z - 1, Y.base], [HALF_Z + 1, Y.base]], false),
    ],
    plan: [
      poly("free-zone-surface", "floor", "body", 1, true, TONE.free, fullRing, true, { region: "free-zone-surface", material: "pvc-free-zone" }),
      poly("court-surface", "floor", "body", 2, true, TONE.court, courtRing, true, { region: "court-surface", material: "pvc-court" }),
      ...[...boundary, ...inner, ...extension, ...service, ...coach].map((q) => planRect(q, "floor", "detail", 3, TONE.line, { material: "line-paint" })),
      ...HANDS.map(([hand, sz]) => ({ id: `socket-cover-${hand}`, bone: "floor", role: "detail", z: 4, filled: true, tone: TONE.brass, kind: "ellipse", cx: 0, cy: sz * SOCKET_Z, rx: SOCKET_R, ry: SOCKET_R, material: "brass-cover" })),
    ],
  }, {
    silhouette: t("Plan: the 31 x 19 m playing area as one rectangle with the 18 x 9 m court in its second colour. Side and front: the 40 mm build-up as three bands, foam, plywood and surface, on the line of the screed.", "Grundriss: die Spielfläche 31 x 19 m als ein Rechteck mit dem Feld 18 x 9 m in seiner zweiten Farbe. Seite und Ansicht: der 40-mm-Aufbau als drei Bänder, Schaum, Sperrholz und Belag, auf der Estrichlinie."),
    retained: t("Every FIVB line at its true 50 mm: side and end lines inside the court, the centre line on the net axis, the attack lines with their rear edge 3 m from the axis, their five-dash extensions to 1.75 m, the service marks 200 mm behind the end lines, the coach restriction lines 1.75 m outside the right side line, and the two sleeve covers 1 m outside the side lines.", "Jede FIVB-Linie in ihren echten 50 mm: Seiten- und Grundlinien innerhalb des Feldes, die Mittellinie auf der Netzachse, die Angriffslinien mit der Hinterkante 3 m von der Achse, ihre Verlängerungen aus fünf Strichen bis 1,75 m, die Aufschlagmarken 200 mm hinter den Grundlinien, die Coachlinien 1,75 m außerhalb der rechten Seitenlinie und die zwei Hülsendeckel 1 m außerhalb der Seitenlinien."),
    merged: t("The 0.3 mm paint and the 1 mm cover rim merge into the surface band in side and front view.", "Die 0,3 mm Farbe und der 1 mm hohe Deckelrand gehen in Seite und Ansicht im Belagsband auf."),
    omitted: t("Welded seams of the PVC sheets, the joints of the plywood panels and the hall around the playing area.", "Schweißnähte der PVC-Bahnen, die Fugen der Sperrholzplatten und die Halle um die Spielfläche."),
    thinElements: t("The 7 mm surface band is 0.14 mm on paper and prints by its 0.25 mm outline; the lines are 1 mm wide filled strips.", "Das 7-mm-Belagsband misst 0,14 mm auf dem Papier und druckt durch seine 0,25-mm-Kontur; die Linien sind 1 mm breite gefüllte Streifen."),
    hatching: t("None: the layers are told apart by tone.", "Keine: die Schichten unterscheiden sich im Tonwert."),
    styles: t("Court in the lighter tone, free zone darker, lines nearly white, covers mid grey.", "Feld im helleren Ton, Freizone dunkler, Linien fast weiß, Deckel mittelgrau."),
    overlays: t("Thermal colours bind to the two surface regions; loads act as arrows on the surface.", "Thermische Farben binden an die zwei Flächenregionen; Lasten wirken als Pfeile auf der Oberfläche."),
  });
}

{
  const body = [
    box(O, "subfloor", "plywood-birch", "body", TONE.ply, [-HALF_X, HALF_X], [Y.base, Y.pvc], [-HALF_Z, HALF_Z], { sheet: true }),
    box(O, "court-surface", "pvc-court", "body", TONE.court, [-9, 9], [Y.pvc, Y.top], [-4.5, 4.5], { sheet: true }),
    plate(O, "free-zone-surface", "pvc-free-zone", "body", TONE.free, fullRing, [courtRing], [Y.pvc, Y.top], { sheet: true }),
    ...[...boundary, ...inner].map((q) => line(q)),
    ...dashes(),
    ...coachDashes(),
    socket("left", 1),
    socket("right", -1),
  ];
  volumes["100"] = volume("100", body, thermalOf(body.filter((solid) => solid.id !== "subfloor"), regionOf), [
    { id: "m-floor", of: "subfloor", member: "floor", part: "member" },
    mass(0.015, 0.012),
  ], [
    t("Body, authored for 20 mm: plywood and foam merge into one 33 mm subfloor plate under the whole playing area; the 7 mm surface stays as the court sheet and the free-zone sheet around it; all lines, dashes, marks and the two sleeve covers are kept as at 1:50.", "Körper, für 20 mm gebaut: Sperrholz und Schaum gehen in einer 33-mm-Unterbodenplatte unter der ganzen Spielfläche auf; der 7-mm-Belag bleibt als Feldblatt und als Freizonenblatt darum; alle Linien, Striche, Marken und die zwei Hülsendeckel bleiben wie bei 1:50."),
    t("Thermal: the two surface sheets carry their regions, the subfloor is their hidden layer. Structure: the subfloor plate is the member.", "Thermisch: die zwei Belagsblätter tragen ihre Regionen, der Unterboden ist ihre verdeckte Schicht. Tragwerk: die Unterbodenplatte ist das Bauteil."),
  ]);
  representations["100"] = representation("100", pens(0.18, 0.13, null, 0.35), {
    elevation: [
      poly("subfloor", "floor", "body", 2, true, TONE.ply, [[0, Y.base - O.y], [2 * HALF_X, Y.base - O.y], [2 * HALF_X, Y.pvc - O.y], [0, Y.pvc - O.y]], true, { regions: ["free-zone-surface", "court-surface"], material: "plywood-birch" }),
      poly("free-zone-surface", "floor", "body", 3, true, TONE.free, [[0, Y.pvc - O.y], [2 * HALF_X, Y.pvc - O.y], [2 * HALF_X, Y.top - O.y], [0, Y.top - O.y]], true, { regions: ["free-zone-surface", "court-surface"], material: "pvc-free-zone" }),
      poly("screed", "floor", "ground", 0.1, false, 0.5, [[-1.5, Y.base - O.y], [2 * HALF_X + 1.5, Y.base - O.y]], false),
    ],
    front: [
      poly("subfloor", "floor", "body", 2, true, TONE.ply, [[-HALF_Z, Y.base], [HALF_Z, Y.base], [HALF_Z, Y.pvc], [-HALF_Z, Y.pvc]], true, { regions: ["free-zone-surface", "court-surface"], material: "plywood-birch" }),
      poly("free-zone-surface", "floor", "body", 3, true, TONE.free, [[-HALF_Z, Y.pvc], [HALF_Z, Y.pvc], [HALF_Z, Y.top], [-HALF_Z, Y.top]], true, { regions: ["free-zone-surface", "court-surface"], material: "pvc-free-zone" }),
      poly("screed", "floor", "ground", 0.1, false, 0.5, [[-HALF_Z - 1.5, Y.base], [HALF_Z + 1.5, Y.base]], false),
    ],
    plan: [
      poly("free-zone-surface", "floor", "body", 1, true, TONE.free, fullRing, true, { region: "free-zone-surface", material: "pvc-free-zone" }),
      poly("court-surface", "floor", "body", 2, true, TONE.court, courtRing, true, { region: "court-surface", material: "pvc-court" }),
      ...[...boundary, ...inner, ...extension, ...service, ...coach].map((q) => planRect(q, "floor", "detail", 3, TONE.line, { material: "line-paint" })),
      ...HANDS.map(([hand, sz]) => ({ id: `socket-cover-${hand}`, bone: "floor", role: "detail", z: 4, filled: true, tone: TONE.brass, kind: "ellipse", cx: 0, cy: sz * SOCKET_Z, rx: SOCKET_R, ry: SOCKET_R, material: "brass-cover" })),
    ],
  }, {
    silhouette: t("Plan: playing area 31 x 19 m with the court 18 x 9 m. Side and front: the build-up as two bands, 33 mm subfloor and 7 mm surface.", "Grundriss: Spielfläche 31 x 19 m mit dem Feld 18 x 9 m. Seite und Ansicht: der Aufbau als zwei Bänder, 33 mm Unterboden und 7 mm Belag."),
    retained: t("All lines at 50 mm (0.5 mm on paper), the dashes of the attack-line extensions and coach lines, the service marks and the sleeve covers.", "Alle Linien mit 50 mm (0,5 mm auf dem Papier), die Striche der Angriffslinien-Verlängerungen und Coachlinien, die Aufschlagmarken und die Hülsendeckel."),
    merged: t("Foam and plywood are one subfloor band; paint and cover rims merge into the surface in side and front view.", "Schaum und Sperrholz sind ein Unterbodenband; Farbe und Deckelränder gehen in Seite und Ansicht im Belag auf."),
    omitted: t("Seams, panel joints and the hall.", "Nähte, Plattenfugen und die Halle."),
    thinElements: t("The 7 mm surface is 0.07 mm on paper and prints by its 0.18 mm outline; lines stay filled strips with a 0.13 mm outline to 1:150.", "Der 7-mm-Belag misst 0,07 mm auf dem Papier und druckt durch seine 0,18-mm-Kontur; die Linien bleiben gefüllte Streifen mit 0,13-mm-Kontur bis 1:150."),
    hatching: t("None.", "Keine."),
    styles: t("Court lighter, free zone darker, lines nearly white.", "Feld heller, Freizone dunkler, Linien fast weiß."),
    overlays: t("Thermal colours bind to the two surface regions.", "Thermische Farben binden an die zwei Flächenregionen."),
  });
}

{
  const kept = [...boundary, ...inner];
  const body = [
    box(O, "court-floor", "pvc-court", "body", TONE.court, [-9, 9], [Y.base, Y.top], [-4.5, 4.5], { sheet: true }),
    plate(O, "free-zone-floor", "pvc-free-zone", "body", TONE.free, fullRing, [courtRing], [Y.base, Y.top], { sheet: true }),
    ...kept.map((q) => line(q)),
    ...dashes(),
  ];
  volumes["200"] = volume("200", body, thermalOf(body, regionOf), [
    { id: "m-floor", of: "free-zone-floor", member: "floor", part: "member" },
    mass(0.03, 0.02),
  ], [
    t("Body, authored for 40 mm: the whole 40 mm build-up is one plate per colour, the court and the free zone around it; boundary, centre and attack lines, the dashed extensions and the service marks stay as 50 mm sheets; the coach restriction lines and the sleeve covers are left out.", "Körper, für 40 mm gebaut: der ganze 40-mm-Aufbau ist eine Platte je Farbe, das Feld und die Freizone darum; Begrenzungs-, Mittel- und Angriffslinien, die gestrichelten Verlängerungen und die Aufschlagmarken bleiben als 50-mm-Blätter; die Coachlinien und die Hülsendeckel entfallen."),
    t("Thermal: the two plates carry the surface regions with their tops. Structure: the free-zone plate is the member.", "Thermisch: die zwei Platten tragen die Flächenregionen mit ihren Oberseiten. Tragwerk: die Freizonenplatte ist das Bauteil."),
  ]);
  representations["200"] = representation("200", pens(0.18, 0.13, null, 0.25), {
    elevation: [
      poly("free-zone-floor", "floor", "body", 2, true, TONE.free, [[0, -DEPTH / 2], [2 * HALF_X, -DEPTH / 2], [2 * HALF_X, DEPTH / 2], [0, DEPTH / 2]], true, { regions: ["free-zone-surface", "court-surface"], material: "pvc-free-zone" }),
      poly("screed", "floor", "ground", 0.1, false, 0.5, [[-2, -DEPTH / 2], [2 * HALF_X + 2, -DEPTH / 2]], false),
    ],
    front: [
      poly("free-zone-floor", "floor", "body", 2, true, TONE.free, ring(-HALF_Z, HALF_Z, Y.base, Y.top), true, { regions: ["free-zone-surface", "court-surface"], material: "pvc-free-zone" }),
      poly("screed", "floor", "ground", 0.1, false, 0.5, [[-HALF_Z - 2, Y.base], [HALF_Z + 2, Y.base]], false),
    ],
    plan: [
      poly("free-zone-floor", "floor", "body", 1, true, TONE.free, fullRing, true, { region: "free-zone-surface", material: "pvc-free-zone" }),
      poly("court-floor", "floor", "body", 2, true, TONE.court, courtRing, true, { region: "court-surface", material: "pvc-court" }),
      ...[...kept, ...extension, ...service].map((q) => planRect(q, "floor", "detail", 3, TONE.line, { material: "line-paint" })),
    ],
  }, {
    silhouette: t("Plan: playing area and court as two rectangles. Side and front: one 40 mm band.", "Grundriss: Spielfläche und Feld als zwei Rechtecke. Seite und Ansicht: ein 40-mm-Band."),
    retained: t("Boundary, centre and attack lines, the dashed extensions and the service marks.", "Begrenzungs-, Mittel- und Angriffslinien, die gestrichelten Verlängerungen und die Aufschlagmarken."),
    merged: t("All three layers of the build-up are one band.", "Alle drei Schichten des Aufbaus sind ein Band."),
    omitted: t("Coach restriction lines, sleeve covers, seams and joints.", "Coachlinien, Hülsendeckel, Nähte und Fugen."),
    thinElements: t("Lines are 0.25 mm strips with a 0.13 mm outline and print to 1:350; the 40 mm band prints by its 0.18 mm outline.", "Die Linien sind 0,25-mm-Streifen mit 0,13-mm-Kontur und drucken bis 1:350; das 40-mm-Band druckt durch seine 0,18-mm-Kontur."),
    hatching: t("None.", "Keine."),
    styles: t("Two tones for court and free zone, lines nearly white.", "Zwei Tonwerte für Feld und Freizone, Linien fast weiß."),
    overlays: t("Thermal colours bind to the two surface regions.", "Thermische Farben binden an die zwei Flächenregionen."),
  });
}

{
  const body = [
    box(O, "court-floor", "pvc-court", "body", TONE.court, [-9, 9], [Y.base, Y.top], [-4.5, 4.5], { sheet: true }),
    plate(O, "free-zone-floor", "pvc-free-zone", "body", TONE.free, fullRing, [courtRing], [Y.base, Y.top], { sheet: true }),
    ...inner.map((q) => line({ ...q, z0: -4.5, z1: 4.5 }, { texture: true, sheet: undefined })),
  ].map((solid) => JSON.parse(JSON.stringify(solid)) as Json);
  volumes["500"] = volume("500", body, thermalOf(body, regionOf), [
    { id: "m-floor", of: "free-zone-floor", member: "floor", part: "member" },
    mass(0.06, 0.02),
  ], [
    t("Body, authored for 100 mm: one plate per colour; the boundary lines are the edge of the court plate, the centre line and the two attack lines remain as texture sheets from side line to side line because the 1:500 plan draws them as strokes; every dash and mark is below 100 mm and left out.", "Körper, für 100 mm gebaut: eine Platte je Farbe; die Begrenzungslinien sind die Kante der Feldplatte, die Mittellinie und die zwei Angriffslinien bleiben als Texturblätter von Seitenlinie zu Seitenlinie, weil der Grundriss 1:500 sie als Striche zeichnet; jeder Strich und jede Marke liegt unter 100 mm und entfällt."),
    t("Thermal: the two plates carry the surface regions. Structure: the free-zone plate is the member.", "Thermisch: die zwei Platten tragen die Flächenregionen. Tragwerk: die Freizonenplatte ist das Bauteil."),
  ]);
  representations["500"] = representation("500", pens(0.18, 0.13, 0.1, 0.18), {
    elevation: [
      poly("free-zone-floor", "floor", "body", 2, true, TONE.free, [[0, -DEPTH / 2], [2 * HALF_X, -DEPTH / 2], [2 * HALF_X, DEPTH / 2], [0, DEPTH / 2]], true, { regions: ["free-zone-surface", "court-surface"], material: "pvc-free-zone" }),
      poly("screed", "floor", "ground", 0.1, false, 0.5, [[-4, -DEPTH / 2], [2 * HALF_X + 4, -DEPTH / 2]], false),
    ],
    front: [
      poly("free-zone-floor", "floor", "body", 2, true, TONE.free, ring(-HALF_Z, HALF_Z, Y.base, Y.top), true, { regions: ["free-zone-surface", "court-surface"], material: "pvc-free-zone" }),
      poly("screed", "floor", "ground", 0.1, false, 0.5, [[-HALF_Z - 4, Y.base], [HALF_Z + 4, Y.base]], false),
    ],
    plan: [
      poly("free-zone-floor", "floor", "body", 1, true, TONE.free, fullRing, true, { region: "free-zone-surface", material: "pvc-free-zone" }),
      poly("court-floor", "floor", "body", 2, true, TONE.court, courtRing, true, { region: "court-surface", material: "pvc-court" }),
      ...inner.map((q) => poly(q.id, "floor", "texture", 3, false, TONE.line, [[(q.x0 + q.x1) / 2, -4.5], [(q.x0 + q.x1) / 2, 4.5]], false, { material: "line-paint" })),
    ],
  }, {
    silhouette: t("Plan: playing area and court as two rectangles of 62 x 38 mm and 36 x 18 mm. Side and front: one band.", "Grundriss: Spielfläche und Feld als zwei Rechtecke von 62 x 38 mm und 36 x 18 mm. Seite und Ansicht: ein Band."),
    retained: t("The court outline, the centre line and the two attack lines.", "Der Feldumriss, die Mittellinie und die zwei Angriffslinien."),
    merged: t("The boundary lines are the outline of the court; the build-up is one band.", "Die Begrenzungslinien sind der Umriss des Feldes; der Aufbau ist ein Band."),
    omitted: t("Dashed extensions, service marks, coach lines and sleeve covers: all below 0.2 mm on paper.", "Gestrichelte Verlängerungen, Aufschlagmarken, Coachlinien und Hülsendeckel: alle unter 0,2 mm auf dem Papier."),
    thinElements: t("Centre and attack lines are 0.1 mm strokes; the 40 mm band (0.08 mm) prints by its 0.18 mm outline to 1:1000.", "Mittel- und Angriffslinien sind 0,1-mm-Striche; das 40-mm-Band (0,08 mm) druckt durch seine 0,18-mm-Kontur bis 1:1000."),
    hatching: t("None.", "Keine."),
    styles: t("Two tones only.", "Nur zwei Tonwerte."),
    overlays: t("Thermal colours bind to the two surface regions.", "Thermische Farben binden an die zwei Flächenregionen."),
  });
}

const layersOf = (colour: string): Json[] => [
  layer("elastic-foam", t("Bonded polyurethane foam 15 mm, the elastic layer", "Polyurethan-Verbundschaum 15 mm, die elastische Schicht"), "insulation", "pu-foam-elastic", FOAM, 0.045, DENSITY.foam, 1500, "iso-10456-2007"),
  layer("load-distribution", t("Two layers of 9 mm birch plywood, glued and stapled crosswise", "Zwei Lagen 9 mm Birkensperrholz, kreuzweise verklebt und geklammert"), "timber", "plywood-birch", PLY, 0.17, DENSITY.ply, 1600, "iso-10456-2007"),
  layer("sports-surface", t("PVC sports sheet 7 mm with foam backing", "PVC-Sportbelag 7 mm mit Schaumrücken"), "polymer", colour, PVC, 0.12, DENSITY.pvc, 1400, "en-14904"),
];
const capacity = (layers: Json[]): number => layers.reduce((sum, item) => sum + Number(item.heatCapacityJM2K), 0);
const surfaceRegion = (id: string, title: Text, material: string, areaM2: number, lengthM: number): Json => ({
  id, title, kind: "surface", model: "passive", material, areaM2: r(areaM2, 3), characteristicLengthM: lengthM, geometry: "horizontal-plate-up", skyViewFactor: 1, layers: layersOf(material), heatCapacityJM2K: capacity(layersOf(material)), ratedPowerW: 0, ratedPowerBasis: "passive", source: "authored-estimate", reference: "en-14904",
});
const bind = (wettedness?: number): Json => ({
  regions: Object.fromEntries(["court-surface", "free-zone-surface"].map((id) => [id, { exposedFraction: 1, sunlitFraction: 0, ...(wettedness === undefined ? {} : { wettedness }) }])),
  emitters: {},
});
const CONTACTS = SIDES.flatMap(([side]) => HANDS.map(([hand]) => `bearing-${side}-${hand}`));
const load = (id: string, title: Text, x: number, z: number, newton: number): Json => ({ id, kind: "occupant", title, bone: "floor", x: r(x - O.x), y: r(-O.y, 5), z, fxN: 0, fyN: -newton, source: "authored-estimate", reference: "mcnitt-gray-1993" });
const standing: [string, number, number][] = [
  ["a-1", 7, -3], ["a-2", 1.5, -3], ["a-3", 1.5, 0], ["a-4", 1.5, 3], ["a-5", 7, 3], ["a-6", 6.5, 0],
  ["b-1", -7, 3], ["b-2", -1.5, 3], ["b-3", -1.5, 0], ["b-4", -1.5, -3], ["b-5", -7, -3], ["b-6", -6.5, 0],
];
const players = (skip: string[] = []): Json[] => standing.filter(([id]) => !skip.includes(id)).map(([id, x, z]) => load(`player-${id}`, t(`Player ${id.toUpperCase().replace("-", " in position ")} standing, 80 kg`, `Spieler ${id.toUpperCase().replace("-", " auf Position ")} stehend, 80 kg`), x, z, 785));
const landing = [
  load("attacker-landing", t("Outside hitter of team A landing from the spike on both feet, peak 4.3 times body weight of 80 kg", "Außenangreifer von Team A landet nach dem Schmetterschlag auf beiden Füßen, Spitze 4,3-faches Körpergewicht bei 80 kg"), 0.9, 3.1, 3375),
  load("blocker-landing-middle", t("Middle blocker of team B landing from the block, peak 3 times body weight of 85 kg", "Mittelblocker von Team B landet nach dem Block, Spitze 3-faches Körpergewicht bei 85 kg"), -0.5, 2.6, 2500),
  load("blocker-landing-outside", t("Outside blocker of team B landing from the block, peak 3 times body weight of 80 kg", "Außenblocker von Team B landet nach dem Block, Spitze 3-faches Körpergewicht bei 80 kg"), -0.5, 3.5, 2355),
];

const anchors: Json[] = [
  ...SIDES.flatMap(([side, sx]) => HANDS.map(([hand, sz]) => anchor(O, `bearing-${side}-${hand}`, "contact", sx * HALF_X / 2, Y.base, sz * HALF_Z / 2, t(`Bearing of the ${hand} quarter of half ${side.toUpperCase()} on the screed`, `Auflager des ${hand === "left" ? "linken" : "rechten"} Viertels der Hälfte ${side.toUpperCase()} auf dem Estrich`), { support: "contact", normalDeg: 90, footprintLengthM: HALF_X, footprintWidthM: HALF_Z, frictionCoefficient: 0.6 }))),
  anchor(O, "court-centre", "attachment", 0, 0, 0, t("Centre of the court on the playing surface: the net axis crosses the long axis", "Feldmitte auf der Spielfläche: die Netzachse kreuzt die Längsachse")),
  ...SIDES.flatMap(([side, sx]) => HANDS.map(([hand, sz]) => anchor(O, `corner-${side}-${hand}`, "attachment", sx * 9, 0, sz * 4.5, t(`Outer corner of the court, half ${side.toUpperCase()}, ${hand} (end line meets side line)`, `Äußere Feldecke, Hälfte ${side.toUpperCase()}, ${hand === "left" ? "links" : "rechts"} (Grundlinie trifft Seitenlinie)`)))),
  ...HANDS.map(([hand, sz]) => anchor(O, `centre-line-${hand}`, "attachment", 0, 0, sz * 4.5, t(`End of the centre-line axis at the outer edge of the ${hand} side line`, `Ende der Mittellinienachse an der Außenkante der ${hand === "left" ? "linken" : "rechten"} Seitenlinie`))),
  ...SIDES.flatMap(([side, sx]) => HANDS.map(([hand, sz]) => anchor(O, `attack-line-${side}-${hand}`, "attachment", sx * 3, 0, sz * 4.5, t(`Rear edge of the attack line of half ${side.toUpperCase()} at the outer edge of the ${hand} side line, 3 m from the axis`, `Hinterkante der Angriffslinie der Hälfte ${side.toUpperCase()} an der Außenkante der ${hand === "left" ? "linken" : "rechten"} Seitenlinie, 3 m von der Achse`)))),
  ...HANDS.map(([hand, sz]) => anchor(O, `net-post-socket-${hand}`, "attachment", 0, 0, sz * SOCKET_Z, t(`Centre of the ${hand} post sleeve on the net axis, 1 m outside the side line`, `Mitte der ${hand === "left" ? "linken" : "rechten"} Pfostenhülse auf der Netzachse, 1 m außerhalb der Seitenlinie`))),
  ...SIDES.flatMap(([side, sx]) => HANDS.map(([hand, sz]) => anchor(O, `free-zone-${side}-${hand}`, "attachment", sx * HALF_X, 0, sz * HALF_Z, t(`Corner of the free zone, half ${side.toUpperCase()}, ${hand}: 6.5 m behind the end line, 5 m outside the side line`, `Ecke der Freizone, Hälfte ${side.toUpperCase()}, ${hand === "left" ? "links" : "rechts"}: 6,5 m hinter der Grundlinie, 5 m außerhalb der Seitenlinie`)))),
  ...SIDES.map(([side, sx]) => anchor(O, `service-zone-${side}`, "attachment", sx * 9, 0, 0, t(`Middle of the end line of half ${side.toUpperCase()}: front edge of the 9 m wide service zone`, `Mitte der Grundlinie der Hälfte ${side.toUpperCase()}: Vorderkante der 9 m breiten Aufschlagzone`))),
  ...SIDES.map(([side, sx]) => anchor(O, `substitution-zone-${side}`, "attachment", sx * 1.5, 0, -4.5, t(`Middle of the substitution zone of half ${side.toUpperCase()} on the right side line, between the centre line and the attack-line extension on the scorer's side`, `Mitte der Wechselzone der Hälfte ${side.toUpperCase()} an der rechten Seitenlinie, zwischen Mittellinie und Verlängerung der Angriffslinie auf der Schreiberseite`))),
  ...SIDES.map(([side, sx]) => anchor(O, `libero-zone-${side}`, "attachment", sx * 6, 0, -4.5, t(`Middle of the libero replacement zone of half ${side.toUpperCase()} on the right side line, between the attack-line extension and the end line`, `Mitte der Libero-Wechselzone der Hälfte ${side.toUpperCase()} an der rechten Seitenlinie, zwischen Verlängerung der Angriffslinie und Grundlinie`))),
  ...SIDES.map(([side, sx]) => anchor(O, `coach-line-${side}`, "attachment", sx * 6, 0, -6.25, t(`Middle of the coach restriction line of half ${side.toUpperCase()}, 1.75 m outside the right side line`, `Mitte der Coachlinie der Hälfte ${side.toUpperCase()}, 1,75 m außerhalb der rechten Seitenlinie`))),
];

const pose = (id: string, title: Text, description: Text, loads: Json[], wettedness?: number): Json => ({ id, title, description, bones: {}, ground: "authored", contacts: CONTACTS, thermal: bind(wettedness), loads });
const spans = (durationS: number): Json[] => CONTACTS.map((id) => ({ anchor: id, fromS: 0, toS: durationS }));

const asset: Json = {
  id: "volleyball-court",
  category: "objects",
  title: t("Volleyball Court", "Volleyballfeld"),
  summary: t(
    "The indoor volleyball playing area of FIVB world competitions: the 18 x 9 m court in a 31 x 19 m rectangle with a free zone of 5 m beside the side lines and 6.5 m behind the end lines, on an area-elastic synthetic sports floor of 40 mm (7 mm PVC sports sheet in two colours on 18 mm plywood on 15 mm elastic foam). All lines are 50 mm wide: side and end lines inside the court, the centre line under the net, the attack lines 3 m from the axis with their broken extensions of five 150 mm dashes to 1.75 m, the 150 mm service marks 200 mm behind the end lines and the broken coach restriction lines. Anchors give the corners, the ends of the centre and attack lines, the post sleeves 1 m outside the side lines and the zones, so players, net and ball align to it. The net and posts are the separate asset volleyball-net-system.",
    "Die Hallen-Spielfläche der FIVB-Weltwettbewerbe: das Feld 18 x 9 m in einem Rechteck von 31 x 19 m mit einer Freizone von 5 m neben den Seitenlinien und 6,5 m hinter den Grundlinien, auf einem flächenelastischen Kunststoff-Sportboden von 40 mm (7 mm PVC-Sportbelag in zwei Farben auf 18 mm Sperrholz auf 15 mm Elastikschaum). Alle Linien sind 50 mm breit: Seiten- und Grundlinien innerhalb des Feldes, die Mittellinie unter dem Netz, die Angriffslinien 3 m von der Achse mit ihren unterbrochenen Verlängerungen aus fünf 150-mm-Strichen bis 1,75 m, die 150-mm-Aufschlagmarken 200 mm hinter den Grundlinien und die unterbrochenen Coachlinien. Anker geben die Ecken, die Enden der Mittel- und Angriffslinien, die Pfostenhülsen 1 m außerhalb der Seitenlinien und die Zonen an, damit Spieler, Netz und Ball sich daran ausrichten. Netz und Pfosten sind das eigene Asset volleyball-net-system.",
  ),
  tags: [
    { id: "sport", title: t("sport", "Sport") },
    { id: "volleyball", title: t("volleyball", "Volleyball") },
    { id: "court", title: t("court", "Spielfeld") },
    { id: "indoor", title: t("indoor", "Innenraum") },
    { id: "sports-floor", title: t("sports floor", "Sportboden") },
    { id: "fivb", title: t("FIVB", "FIVB") },
  ],
  provenance: {
    author: "Semio staffage content (volleyball wave, Fable 5.2)",
    method: "handcrafted",
    created: "2026-11-30",
    references: [
      { id: "fivb-rules-2025", citation: "Fédération Internationale de Volleyball (2024). Official Volleyball Rules 2025-2028, Rule 1 Playing Area: 1.1 dimensions (court 18 x 9 m, free zone at least 3 m, for FIVB world and official competitions 5 m from the side lines and 6.5 m from the end lines), 1.2 playing surface, 1.3 lines (5 cm wide, attack line 3 m from the axis of the centre line, broken extensions of five 15 cm lines 20 cm apart to 1.75 m, coach restriction line 1.75 m from the side line), 1.4 zones (service zone marks 15 cm long 20 cm behind the end line, substitution zone, libero replacement zone); Rule 2.5 posts 0.50 to 1.00 m outside the side lines.", url: "https://www.fivb.com/volleyball/the-game/official-volleyball-rules/" },
      { id: "en-14904", citation: "EN 14904:2006 Surfaces for sports areas - Indoor surfaces for multi-sports use - Specification (shock absorption, vertical deformation, friction 80 to 110, area-elastic and combined-elastic systems)." },
      { id: "din-18032-2", citation: "DIN V 18032-2:2001 Sports halls - Halls for gymnastics, games and multi-purpose use - Part 2: Sports floors, requirements, testing (area-elastic floors with a load-distribution layer on an elastic layer)." },
      { id: "iso-10456-2007", citation: "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (plywood 700 kg/m3: 0.17 W/(m K), 1600 J/(kg K); polyurethane foam; PVC floor coverings)." },
      { id: "en-1991-1-1", citation: "EN 1991-1-1:2002 Eurocode 1: Actions on structures - Part 1-1, Table 6.2 category C4 (areas for physical activities: 5.0 kN/m2)." },
      { id: "mcnitt-gray-1993", citation: "McNitt-Gray, J. L. (1993). Kinetics of the lower extremities during drop landings from three heights. Journal of Biomechanics 26(9), 1037-1046 (peak vertical ground reaction of landings of several body weights)." },
    ],
    notes: t(
      `Frame: x along the court (half A at +x, half B at -x), z across it (left is +), the playing surface is y = 0 and the build-up reaches down to the screed at y = -0.04 m; the net axis is x = 0. The team benches, the scorer's table, the substitution zones and the coach restriction lines lie on the right (-z); the first referee stands on the left. Lines per FIVB Rule 1.3 lie inside the dimensions they bound; the centre line is centred on the axis; the attack lines occupy 2.95 to 3.00 m. Build-up authored after catalogue-typical area-elastic systems (EN 14904, DIN V 18032-2): 7 mm PVC sports sheet (4.6 kg/m2), two crossed layers of 9 mm birch plywood, 15 mm bonded polyurethane foam, laid floating on the screed, which is not part of the asset. Mass from the modelled volumes: ${FLOOR_KG} kg (18.64 kg/m2 over 589 m2). The two brass covers close the floor sleeves of the net posts 1 m outside the side lines, the outer limit of Rule 2.5. All material parameters are literature values or authored estimates; nothing is measured.`,
      `Achsen: x längs des Feldes (Hälfte A bei +x, Hälfte B bei -x), z quer dazu (links ist +), die Spielfläche ist y = 0 und der Aufbau reicht bis zum Estrich bei y = -0,04 m; die Netzachse ist x = 0. Mannschaftsbänke, Schreibertisch, Wechselzonen und Coachlinien liegen rechts (-z); der erste Schiedsrichter steht links. Linien liegen nach FIVB-Regel 1.3 innerhalb der Maße, die sie begrenzen; die Mittellinie liegt mittig auf der Achse; die Angriffslinien belegen 2,95 bis 3,00 m. Aufbau nach katalogtypischen flächenelastischen Systemen (EN 14904, DIN V 18032-2): 7 mm PVC-Sportbelag (4,6 kg/m2), zwei gekreuzte Lagen 9 mm Birkensperrholz, 15 mm Polyurethan-Verbundschaum, schwimmend auf dem Estrich verlegt, der nicht Teil des Assets ist. Masse aus den modellierten Volumen: ${FLOOR_KG} kg (18,64 kg/m2 auf 589 m2). Die zwei Messingdeckel schließen die Bodenhülsen der Netzpfosten 1 m außerhalb der Seitenlinien, der äußeren Grenze der Regel 2.5. Alle Materialwerte sind Literaturwerte oder Schätzwerte; nichts ist gemessen.`,
    ),
  },
  dimensions: { heightM: r(DEPTH + 0.001), widthM: 2 * HALF_X, depthM: 2 * HALF_Z, massKg: FLOOR_KG },
  materials: [
    { id: "pvc-court", title: t("PVC sports sheet 7 mm, court colour orange", "PVC-Sportbelag 7 mm, Feldfarbe Orange"), emissivity: 0.92, solarAbsorptivity: 0.6, densityKgM3: DENSITY.pvc, conductivityWmK: 0.12, specificHeatJKgK: 1400, source: "authored-estimate", reference: "en-14904" },
    { id: "pvc-free-zone", title: t("PVC sports sheet 7 mm, free-zone colour blue", "PVC-Sportbelag 7 mm, Freizonenfarbe Blau"), emissivity: 0.92, solarAbsorptivity: 0.78, densityKgM3: DENSITY.pvc, conductivityWmK: 0.12, specificHeatJKgK: 1400, source: "authored-estimate", reference: "en-14904" },
    { id: "line-paint", title: t("Two-component polyurethane line paint, white, 0.3 mm", "Zweikomponenten-Polyurethan-Linienfarbe, weiß, 0,3 mm"), emissivity: 0.9, solarAbsorptivity: 0.25, densityKgM3: DENSITY.paint, conductivityWmK: 0.2, specificHeatJKgK: 1500, source: "authored-estimate", reference: "iso-10456-2007" },
    { id: "plywood-birch", title: t("Birch plywood, two crossed layers of 9 mm", "Birkensperrholz, zwei gekreuzte Lagen 9 mm"), emissivity: 0.9, solarAbsorptivity: 0.6, densityKgM3: DENSITY.ply, conductivityWmK: 0.17, specificHeatJKgK: 1600, elasticModulusPa: 9000000000, strengthPa: 40000000, source: "literature", reference: "iso-10456-2007" },
    { id: "pu-foam-elastic", title: t("Bonded polyurethane foam 15 mm, elastic layer", "Polyurethan-Verbundschaum 15 mm, elastische Schicht"), emissivity: 0.9, solarAbsorptivity: 0.7, densityKgM3: DENSITY.foam, conductivityWmK: 0.045, specificHeatJKgK: 1500, source: "authored-estimate", reference: "iso-10456-2007" },
    { id: "brass-cover", title: t("Brass cover plate of the post sleeve, walked matt", "Messingdeckel der Pfostenhülse, matt gelaufen"), emissivity: 0.22, solarAbsorptivity: 0.5, densityKgM3: DENSITY.brass, conductivityWmK: 110, specificHeatJKgK: 380, source: "authored-estimate", reference: "iso-10456-2007" },
  ],
  rig: {
    kind: "structural",
    root: "screed",
    bones: [
      { id: "screed", parent: null, title: t("Screed under the sports floor on the net axis (the hall floor, not part of the asset)", "Estrich unter dem Sportboden auf der Netzachse (der Hallenboden, nicht Teil des Assets)"), x: 0, y: 0, angleDeg: 0, lengthM: 0, joint: { type: "fixed" } },
      { id: "floor", parent: "screed", title: floorTitle("Sports floor of the playing area, along its mid-plane from the end of the free zone behind half B to the end behind half A", "Sportboden der Spielfläche, entlang seiner Mittelebene vom Ende der Freizone hinter Hälfte B bis zum Ende hinter Hälfte A"), x: O.x, y: O.y, angleDeg: 0, lengthM: 2 * HALF_X, joint: { type: "fixed" }, mass: { kg: FLOOR_KG, comX: HALF_X, comY: 0, distribution: "uniform", source: "authored-estimate", reference: "en-14904" }, section: { areaM2: r(2 * HALF_Z * DEPTH), secondMomentM4: r((2 * HALF_Z * DEPTH ** 3) / 12, 8), extremeFibreM: DEPTH / 2, material: "plywood-birch", title: t("Floor build-up 19000 x 40 mm", "Bodenaufbau 19000 x 40 mm") } },
    ],
  },
  anchors,
  representations,
  symbols: [],
  poses: [
    pose("match-ready", t("Ready for the match", "Bereit zum Spiel"), t("The empty playing area before the teams enter: dry surface, hall air at 21 °C, only the floor's own weight on the screed.", "Die leere Spielfläche vor dem Einlauf der Mannschaften: trockener Belag, Hallenluft 21 °C, nur das Eigengewicht des Bodens auf dem Estrich."), []),
    pose("match-play", t("Twelve players in rotation", "Zwölf Spieler in Aufstellung"), t("Both teams stand in their rotation, three front-row and three back-row players per half, 80 kg each on the surface.", "Beide Mannschaften stehen in ihrer Aufstellung, je Hälfte drei Vorder- und drei Hinterspieler, je 80 kg auf dem Belag."), players()),
    pose("spike-landing", t("Landing after spike and block", "Landung nach Angriff und Block"), t("The outside hitter of team A lands from the spike at position 4 while two blockers of team B come down across the net: peak landing forces of three to four body weights on the elastic floor, the other nine players stand.", "Der Außenangreifer von Team A landet nach dem Schmetterschlag auf Position 4, während zwei Blockspieler von Team B gegenüber herunterkommen: Landespitzen vom Drei- bis Vierfachen des Körpergewichts auf dem elastischen Boden, die anderen neun Spieler stehen."), [...landing, ...players(["a-4", "b-2", "b-3"])]),
    pose("damp-mopped", t("Damp mopped between sets", "Zwischen den Sätzen feucht gewischt"), t("The quick moppers have wiped the surface damp: a thin water film on a third of both surfaces evaporates into the hall air.", "Die Wischer haben den Belag feucht gewischt: ein dünner Wasserfilm auf einem Drittel beider Flächen verdunstet in die Hallenluft."), [], 0.33),
  ],
  clips: [
    {
      id: "spike-and-block", title: t("Spike and block landing", "Landung nach Angriff und Block"), description: t("Four seconds around one attack: the hitter and the two blockers are in the air, land within a tenth of a second of each other with their peak forces and settle to their standing weight.", "Vier Sekunden um einen Angriff: Angreifer und zwei Blockspieler sind in der Luft, landen innerhalb einer Zehntelsekunde mit ihren Kraftspitzen und kommen auf ihr Standgewicht zurück."),
      durationS: 4, fps: 50, loop: false, rootMotion: "none",
      keys: [{ t: 0, pose: "spike-landing", ease: "linear" }, { t: 4, pose: "spike-landing", ease: "linear" }],
      contacts: spans(4),
      phases: [
        { id: "flight", fromS: 0, toS: 1.6, title: t("Hitter and blockers in the air", "Angreifer und Block in der Luft") },
        { id: "impact", fromS: 1.6, toS: 2, title: t("Landing peaks", "Landespitzen") },
        { id: "recovery", fromS: 2, toS: 4, title: t("Back to standing weight", "Zurück zum Standgewicht") },
      ],
      events: [
        { t: 1.6, kind: "load-on", title: t("Hitter touches down", "Angreifer setzt auf"), target: "attacker-landing" },
        { t: 1.7, kind: "load-on", title: t("Blockers touch down", "Blockspieler setzen auf"), target: "blocker-landing-middle" },
      ],
      tracks: [
        { target: "load:attacker-landing", ease: "smooth", keys: [{ t: 0, v: 0 }, { t: 1.6, v: 0 }, { t: 1.66, v: 1 }, { t: 1.9, v: 0.3 }, { t: 2.4, v: 0.233 }, { t: 4, v: 0.233 }] },
        { target: "load:blocker-landing-middle", ease: "smooth", keys: [{ t: 0, v: 0 }, { t: 1.7, v: 0 }, { t: 1.76, v: 1 }, { t: 2, v: 0.4 }, { t: 2.5, v: 0.334 }, { t: 4, v: 0.334 }] },
        { target: "load:blocker-landing-outside", ease: "smooth", keys: [{ t: 0, v: 0 }, { t: 1.7, v: 0 }, { t: 1.76, v: 1 }, { t: 2, v: 0.4 }, { t: 2.5, v: 0.333 }, { t: 4, v: 0.333 }] },
      ],
    },
    {
      id: "mop-drying", title: t("Mopped film drying", "Wischfilm trocknet"), description: t("Three minutes after the quick mop: the water film on both surfaces evaporates and the surface returns to hall temperature.", "Drei Minuten nach dem Wischen: der Wasserfilm auf beiden Flächen verdunstet und der Belag kehrt auf Hallentemperatur zurück."),
      durationS: 180, fps: 1, loop: false, rootMotion: "none",
      keys: [{ t: 0, pose: "damp-mopped", ease: "linear" }, { t: 180, pose: "damp-mopped", ease: "linear" }],
      contacts: spans(180),
      phases: [
        { id: "wet", fromS: 0, toS: 60, title: t("Film evaporates", "Film verdunstet") },
        { id: "dry", fromS: 60, toS: 180, title: t("Surface dry", "Belag trocken") },
      ],
      events: [{ t: 60, kind: "thermal", title: t("Surface dry again", "Belag wieder trocken") }],
      tracks: ["court-surface", "free-zone-surface"].map((id) => ({ target: `region:${id}:wettedness`, ease: "smooth", keys: [{ t: 0, v: 0.33 }, { t: 60, v: 0 }, { t: 180, v: 0 }] })),
    },
  ],
  thermal: {
    environment: { airTempC: 21, meanRadiantTempC: 21, relativeHumidity: 0.5, windMS: 0.15, windDirectionDeg: 0, solarWM2: 0, diffuseFraction: 1, pressurePa: 101325 },
    referenceEnvironment: "indoor-heated-winter",
    passengers: [],
    operating: [],
    regions: [
      surfaceRegion("court-surface", t("Court: PVC sports surface in the court colour with its lines", "Feld: PVC-Sportbelag in der Feldfarbe mit seinen Linien"), "pvc-court", COURT_AREA, 9),
      surfaceRegion("free-zone-surface", t("Free zone: PVC sports surface in the free-zone colour with dashes, marks and sleeve covers", "Freizone: PVC-Sportbelag in der Freizonenfarbe mit Strichen, Marken und Hülsendeckeln"), "pvc-free-zone", FREE_AREA, 19),
    ],
    emitters: [],
    assumptions: [
      t("Both regions are passive horizontal surfaces facing the hall: long-wave exchange with the hall surfaces at the mean radiant temperature, natural convection in nearly still air, no sun and no internal heat (0 W, passive). FIVB world competitions hold the hall between 16 and 25 °C.", "Beide Regionen sind passive waagrechte Flächen zur Halle: langwelliger Austausch mit den Hallenflächen bei mittlerer Strahlungstemperatur, freie Konvektion in fast ruhender Luft, keine Sonne und keine innere Wärme (0 W, passiv). FIVB-Weltwettbewerbe halten die Halle zwischen 16 und 25 °C."),
      t("The three layers of the build-up are the layers of each region, innermost first; the underside on the screed, the cut edges and the faces between the layers are interfaces, not surfaces. Lines and sleeve covers are counted with the surface they lie on.", "Die drei Schichten des Aufbaus sind die Schichten jeder Region, die innerste zuerst; die Unterseite auf dem Estrich, die Schnittkanten und die Flächen zwischen den Schichten sind Grenzflächen, keine Oberflächen. Linien und Hülsendeckel zählen zur Fläche, auf der sie liegen."),
    ],
  },
  structure: {
    gravityMS2: 9.80665,
    dynamics: "quasi-static",
    supports: [],
    assumptions: [
      t("The floating floor is idealised as one rigid plate bearing on four contact quarters on the screed; its real elastic deflection under a landing (EN 14904 vertical deformation of a few millimetres) is not resolved. Player loads are point loads on the surface: standing weight 785 N for 80 kg, landing peaks of three to four body weights after McNitt-Gray (1993), all authored estimates.", "Der schwimmende Boden ist als eine starre Platte auf vier Kontaktvierteln auf dem Estrich idealisiert; seine wirkliche elastische Einsenkung unter einer Landung (vertikale Verformung nach EN 14904 von wenigen Millimetern) wird nicht aufgelöst. Spielerlasten sind Punktlasten auf dem Belag: Standgewicht 785 N für 80 kg, Landespitzen vom Drei- bis Vierfachen des Körpergewichts nach McNitt-Gray (1993), alles Schätzwerte."),
      t("Dead load from the layer thicknesses and densities, 18.64 kg/m2; the imposed load of EN 1991-1-1 category C4 (5.0 kN/m2) belongs to the hall slab, not to this asset.", "Eigengewicht aus Schichtdicken und Dichten, 18,64 kg/m2; die Nutzlast nach EN 1991-1-1 Kategorie C4 (5,0 kN/m2) gehört zur Hallendecke, nicht zu diesem Asset."),
    ],
    clinical: false,
  },
  volumes,
  presentation: { defaultPose: "match-ready", defaultClip: "spike-and-block", defaultScale: 200 },
  exports: EXPORTS,
  completion: "authored",
};

save("🪑️objects", asset);
