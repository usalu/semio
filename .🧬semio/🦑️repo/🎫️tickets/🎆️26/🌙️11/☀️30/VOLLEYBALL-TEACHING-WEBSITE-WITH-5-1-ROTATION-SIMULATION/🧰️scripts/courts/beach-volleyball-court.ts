/** 🏖️ Generator of the handcrafted staffage asset `beach-volleyball-court`: the FIVB beach playing area of 26 x 18 m with the 16 x 8 m court of boundary tapes on a 0.40 m sand bed.
 *
 * `repo tools exec bun -- <this file> [--save]` writes the asset to the ticket's generated folder, with `--save` to the catalog. Footprints, ripple fields and tapes are placed by hand below; the script only converts frames and writes JSON.
 *
 * @see https://www.fivb.com/beach-volleyball/the-game/official-beach-volleyball-rules/
 * @see ./lib.ts */
import { EXPORTS, anchor, box, layer, pens, planRect, plate, poly, r, representation, ring, save, t, volume, type Json, type Rect, type Text } from "./lib.ts";

const HALF_X = 13;
const HALF_Z = 9;
const DEPTH = 0.4;
const LOOSE = 0.03;
const TAPE = 0.002;
const CREST = 0.008;
const WAVE = 0.09;
const RIM_UP = 0.006;
const RIM_REST = -LOOSE;
const POST_Z = 5;
const SAND = { bone: "sand", x: -HALF_X, y: -DEPTH / 2 };
const TREAD = { bone: "tread", x: 0, y: 0 };
const RIMS = { bone: "rims", x: 0, y: RIM_REST };
const RIPPLES = { bone: "ripples", x: 0, y: 0 };
const TONE = { sand: 0.86, base: 0.8, tape: 0.22, tread: 0.74, rim: 0.9, cord: 0.3, plate: 0.35 };
const DENSITY = { sand: 1515, tape: 1250 };
const SAND_KG = Math.round(4 * HALF_X * HALF_Z * DEPTH * DENSITY.sand);

const tapes: Rect[] = [
  { id: "side-tape-left", x0: -8, x1: 8, z0: 3.95, z1: 4 },
  { id: "side-tape-right", x0: -8, x1: 8, z0: -4, z1: -3.95 },
  { id: "end-tape-a", x0: 7.95, x1: 8, z0: -3.95, z1: 3.95 },
  { id: "end-tape-b", x0: -8, x1: -7.95, z0: -3.95, z1: 3.95 },
];
const SIDES = [["a", 1], ["b", -1]] as const;
const HANDS = [["left", 1], ["right", -1]] as const;
const side = (hand: string): string => (hand === "left" ? "links" : "rechts");

const FOOT: [number, number][] = [[-0.13, 0], [-0.115, 0.036], [-0.03, 0.042], [0.06, 0.05], [0.115, 0.04], [0.135, 0], [0.115, -0.04], [0.06, -0.05], [-0.03, -0.042], [-0.115, -0.036]];
const RIM: [number, number][] = FOOT.map(([a, b]) => [a * 1.17, b * 1.5]);
const stances: [string, number, number, number][] = [
  ["a-defender", 5, -1, 180], ["a-blocker", 0.9, 1.2, 180], ["a-server", 9.6, -2.5, 180], ["a-passer", 5.5, 2, 172], ["a-hitter", 1.3, -2.4, 190],
  ["b-defender", -5.2, 1.3, 0], ["b-blocker", -0.9, -1, 0], ["b-passer", -6, -2.2, 8], ["b-setter", -3, 2.6, 350], ["b-server", -9.5, 1.8, 0],
];
const strides: [string, number, number, number][] = [["a-stride", 3.2, 0.3, 200], ["b-stride", -2.2, -0.4, 20], ["a-chase", 7.4, -3, 170], ["b-chase", -7.6, 2.9, 350]];
const turn = (points: [number, number][], x: number, z: number, deg: number): [number, number][] => points.map(([a, b]) => [r(x + a * Math.cos((deg * Math.PI) / 180) - b * Math.sin((deg * Math.PI) / 180)), r(z + a * Math.sin((deg * Math.PI) / 180) + b * Math.cos((deg * Math.PI) / 180))]);
const feet: { id: string; x: number; z: number; deg: number }[] = [
  ...stances.flatMap(([id, x, z, deg]) => [1, -1].map((s) => ({ id: `${id}-${s > 0 ? "l" : "r"}`, x: r(x - s * 0.13 * Math.sin((deg * Math.PI) / 180) + s * 0.03 * Math.cos((deg * Math.PI) / 180)), z: r(z + s * 0.13 * Math.cos((deg * Math.PI) / 180) + s * 0.03 * Math.sin((deg * Math.PI) / 180)), deg: deg + s * 7 }))),
  ...strides.map(([id, x, z, deg]) => ({ id, x, z, deg })),
];
const fields: { id: string; x: number; z0: number; z1: number; count: number }[] = [
  { id: "ripples-a-left", x: 10.2, z0: 5.6, z1: 8.2, count: 22 },
  { id: "ripples-b-right", x: -12.4, z0: -8.3, z1: -5.9, count: 20 },
  { id: "ripples-a-right", x: 9.9, z0: -8, z1: -6.2, count: 18 },
  { id: "ripples-b-left", x: -12, z0: 5.4, z1: 7.6, count: 22 },
];
const corners = SIDES.flatMap(([s, sx]) => HANDS.map(([hand, sz]) => ({ id: `${s}-${hand}`, sx, sz })));

const tape = (q: Rect, extra: Json = {}): Json => box(SAND, q.id, "tape-webbing", "detail", TONE.tape, [q.x0, q.x1], [0, TAPE], [q.z0, q.z1], { sheet: true, ...extra });
const ripple = (field: (typeof fields)[number], radius: number, step: number, count: number): Json => ({
  id: field.id, kind: "capsule", bone: "ripples", material: "sand-quartz", role: "texture", tone: TONE.rim, texture: true,
  p0: [field.x, r(CREST - radius, 5), field.z0], p1: [field.x, r(CREST - radius, 5), field.z1], r0: radius, r1: radius, repeat: { count, translation: [step, 0, 0] },
});
const fullRing = ring(-HALF_X, HALF_X, -HALF_Z, HALF_Z);
const ALL_BUT_TOP = ["-u", "+u", "-v", "-w", "+w"];
const thermalOf = (solids: Json[]): Json[] => solids.map((solid) => ({ id: `th-${solid.id}`, of: solid.id, region: "sand-surface", ...(solid.material === "sand-quartz" && solid.bone === "sand" ? { layer: "sand-bed" } : {}), sectionFaces: solid.kind === "capsule" ? ["-v"] : ALL_BUT_TOP }));
const mass = (across: number, up: number): Json => ({ id: "mass-sand", kind: "ellipsoid", bone: "sand", material: "sand-quartz", role: "detail", tone: 0.3, radii: [across, up, across], transform: { translation: [HALF_X, 0, 0] }, member: "sand", part: "mass" });
const bed = (tone: number, extra: Json = {}): Json => poly("sand-bed", "sand", "body", 2, true, tone, [[0, -DEPTH / 2], [2 * HALF_X, -DEPTH / 2], [2 * HALF_X, DEPTH / 2], [0, DEPTH / 2]], true, { region: "sand-surface", material: "sand-quartz", ...extra });
const frontBed = (tone: number, extra: Json = {}): Json => poly("sand-bed", "sand", "body", 2, true, tone, ring(-HALF_Z, HALF_Z, -DEPTH, 0), true, { region: "sand-surface", material: "sand-quartz", ...extra });
const subsoil = (reach: number): { elevation: Json; front: Json } => ({
  elevation: poly("subsoil", "sand", "ground", 0.1, false, 0.5, [[-reach, DEPTH / 2], [0, DEPTH / 2], [0, -DEPTH / 2], [2 * HALF_X, -DEPTH / 2], [2 * HALF_X, DEPTH / 2], [2 * HALF_X + reach, DEPTH / 2]], false),
  front: poly("subsoil", "sand", "ground", 0.1, false, 0.5, [[-HALF_Z - reach, 0], [-HALF_Z, 0], [-HALF_Z, -DEPTH], [HALF_Z, -DEPTH], [HALF_Z, 0], [HALF_Z + reach, 0]], false),
});

const volumes: Record<string, Json> = {};
const representations: Record<string, Json> = {};

{
  const holes = feet.map((foot) => turn(FOOT, foot.x, foot.z, foot.deg));
  const body = [
    box(SAND, "sand-base", "sand-quartz", "body", TONE.base, [-HALF_X, HALF_X], [-DEPTH, -LOOSE], [-HALF_Z, HALF_Z]),
    plate(SAND, "sand-top", "sand-quartz", "body", TONE.sand, fullRing, holes, [-LOOSE, 0]),
    ...feet.map((foot) => plate(TREAD, `tread-${foot.id}`, "sand-quartz", "detail", TONE.tread, turn(FOOT, foot.x, foot.z, foot.deg), [], [-LOOSE, 0])),
    ...feet.map((foot) => plate(RIMS, `rim-${foot.id}`, "sand-quartz", "texture", TONE.rim, turn(RIM, foot.x, foot.z, foot.deg), [turn(FOOT, foot.x, foot.z, foot.deg)], [RIM_REST - 0.011, RIM_REST], { texture: true })),
    ...fields.map((field) => ripple(field, 0.03, WAVE, field.count)),
    ...tapes.map((q) => tape(q)),
    ...corners.flatMap(({ id, sx, sz }) => [
      { id: `anchor-cord-${id}`, kind: "capsule", bone: "sand", material: "elastic-cord", role: "detail", tone: TONE.cord, slender: true, p0: [r(sx * 8 - SAND.x), r(-0.001 - SAND.y), sz * 4], p1: [r(sx * 8.2 - SAND.x), r(-0.3 - SAND.y), sz * 4.2], r0: 0.004, r1: 0.004 },
      box(SAND, `anchor-plate-${id}`, "hdpe-anchor", "detail", TONE.plate, [sx * 8.2 - 0.1, sx * 8.2 + 0.1], [-0.305, -0.295], [sz * 4.2 - 0.1, sz * 4.2 + 0.1], { sheet: true }),
    ]),
  ];
  volumes["50"] = volume("50", body, thermalOf(body.filter((solid) => !String(solid.id).startsWith("anchor-"))), [
    { id: "m-sand", of: "sand-base", member: "sand", part: "member" },
    mass(0.02, 0.012),
  ], [
    t("Body, authored for 10 mm: the 0.40 m sand bed as a 0.37 m base under a 30 mm loose top layer that has a hole for each of the 24 footprints; each footprint is a 27 x 10 cm plug of the top layer on the bone tread, flush when raked and pressed 30 mm down when played, with a rim of displaced sand on the bone rims that lies under the surface when raked and stands 6 mm proud when played.", "Körper, für 10 mm gebaut: das 0,40 m tiefe Sandbett als 0,37 m Unterlage unter einer 30 mm lockeren Deckschicht, die für jeden der 24 Fußabdrücke ein Loch hat; jeder Abdruck ist ein 27 x 10 cm großer Pfropfen der Deckschicht am Knochen tread, geharkt bündig und bespielt 30 mm eingedrückt, mit einem Wulst aus verdrängtem Sand am Knochen rims, der geharkt unter der Oberfläche liegt und bespielt 6 mm übersteht."),
    t("Four fields of wind ripples in the untrodden corners of the free zone: crests across the wind every 90 mm, 8 mm high and about 40 mm wide, texture capsules sunk into the surface on the bone ripples, which carries them downwind by one wavelength. The four boundary tapes are 50 mm sheets of 2 mm webbing on the sand; at each corner an 8 mm elastic cord runs outward and down to a buried 200 mm anchor plate 0.30 m deep.", "Vier Felder von Windrippeln in den unbetretenen Ecken der Freizone: Kämme quer zum Wind alle 90 mm, 8 mm hoch und etwa 40 mm breit, als Texturkapseln in die Oberfläche eingelassen am Knochen ripples, der sie um eine Wellenlänge mit dem Wind trägt. Die vier Begrenzungsbänder sind 50 mm breite Blätter aus 2 mm Gurtband auf dem Sand; an jeder Ecke läuft eine 8-mm-Gummileine nach außen und unten zu einer 0,30 m tief vergrabenen 200-mm-Ankerplatte."),
    t("Thermal: base and top layer are the sand layer of the one surface region, treads, rims, ripples and tapes count to it. Structure: the base is the member of the sand bone.", "Thermisch: Unterlage und Deckschicht sind die Sandschicht der einen Flächenregion, Abdrücke, Wülste, Rippel und Bänder zählen dazu. Tragwerk: die Unterlage ist das Bauteil des Sandknochens."),
  ]);
  const ground = subsoil(1);
  const top = (points: [number, number][]): Json => poly("sand-top", "sand", "body", 3, true, TONE.sand, points, true, { region: "sand-surface", material: "sand-quartz", penMm: 0.13 });
  representations["50"] = representation("50", pens(0.25, 0.18, 0.1, 0.5), {
    elevation: [
      poly("sand-base", "sand", "body", 2, true, TONE.base, [[0, -DEPTH / 2], [2 * HALF_X, -DEPTH / 2], [2 * HALF_X, DEPTH / 2 - LOOSE], [0, DEPTH / 2 - LOOSE]], true, { region: "sand-surface", material: "sand-quartz" }),
      top([[0, DEPTH / 2 - LOOSE], [2 * HALF_X, DEPTH / 2 - LOOSE], [2 * HALF_X, DEPTH / 2], [0, DEPTH / 2]]),
      ground.elevation,
    ],
    front: [
      poly("sand-base", "sand", "body", 2, true, TONE.base, ring(-HALF_Z, HALF_Z, -DEPTH, -LOOSE), true, { region: "sand-surface", material: "sand-quartz" }),
      top(ring(-HALF_Z, HALF_Z, -LOOSE, 0)),
      ground.front,
    ],
    plan: [
      ...feet.map((foot) => poly(`tread-${foot.id}`, "rims", "texture", 1, false, TONE.tread, turn(FOOT, foot.x, foot.z, foot.deg), true, { material: "sand-quartz" })),
      poly("sand-top", "sand", "body", 2, true, TONE.sand, fullRing, true, { region: "sand-surface", material: "sand-quartz" }),
      ...fields.flatMap((field) => Array.from({ length: field.count }, (_, k) => poly(`${field.id}-${k + 1}`, "ripples", "texture", 3, false, TONE.tread, [[field.x + k * WAVE, field.z0], [field.x + k * WAVE, field.z1]], false, { material: "sand-quartz" }))),
      ...tapes.map((q) => planRect(q, "sand", "detail", 4, TONE.tape, { material: "tape-webbing", penMm: 0.13 })),
    ],
  }, {
    silhouette: t("Plan: the 26 x 18 m sand rectangle with the 16 x 8 m court of four dark tapes. Side and front: the 0.40 m bed sunk into the subsoil, the loose 30 mm top layer as its own band.", "Grundriss: das Sandrechteck 26 x 18 m mit dem Feld 16 x 8 m aus vier dunklen Bändern. Seite und Ansicht: das 0,40 m tiefe Bett im Untergrund, die lockere 30-mm-Deckschicht als eigenes Band."),
    retained: t("The four 50 mm tapes, 24 footprints as outlines where the players of both teams serve, pass, set, block and land, and four ripple fields in the corners of the free zone with a crest every 90 mm.", "Die vier 50-mm-Bänder, 24 Fußabdrücke als Umrisse, wo die Spieler beider Teams aufschlagen, annehmen, zuspielen, blocken und landen, und vier Rippelfelder in den Ecken der Freizone mit einem Kamm alle 90 mm."),
    merged: t("Rim and tread of a footprint are one outline; the 2 mm tapes, the 6 mm rims and the 8 mm crests merge into the top band in side and front view.", "Wulst und Abdruck sind ein Umriss; die 2-mm-Bänder, die 6-mm-Wülste und die 8-mm-Kämme gehen in Seite und Ansicht im Deckband auf."),
    omitted: t("The buried corner anchors and cords, the drainage under the bed, net, posts and referee stand.", "Die vergrabenen Eckanker und Leinen, die Drainage unter dem Bett, Netz, Pfosten und Schiedsrichterstuhl."),
    thinElements: t("Footprints and ripple crests are 0.1 mm texture strokes; the footprints are drawn under the sand and appear only when the rims rise in the played and settled states.", "Fußabdrücke und Rippelkämme sind 0,1-mm-Texturstriche; die Abdrücke sind unter dem Sand gezeichnet und erscheinen nur, wenn die Wülste im bespielten und gesetzten Zustand aufsteigen."),
    hatching: t("None: sand is told by its light tone and its relief strokes.", "Keine: Sand zeigt sich durch seinen hellen Ton und seine Reliefstriche."),
    styles: t("Light sand, slightly darker base, dark tapes.", "Heller Sand, etwas dunklere Unterlage, dunkle Bänder."),
    overlays: t("Thermal colours bind to the sand surface; player loads act as arrows on it.", "Thermische Farben binden an die Sandoberfläche; Spielerlasten wirken als Pfeile darauf."),
  });
}

{
  const body = [
    box(SAND, "sand-bed", "sand-quartz", "body", TONE.sand, [-HALF_X, HALF_X], [-DEPTH, 0], [-HALF_Z, HALF_Z]),
    ...fields.map((field) => ripple({ ...field, z0: field.z0 + 0.1, z1: field.z1 - 0.1 }, 0.045, 2 * WAVE, field.count / 2)),
    ...tapes.map((q) => tape(q)),
  ];
  volumes["100"] = volume("100", body, thermalOf(body), [
    { id: "m-sand", of: "sand-bed", member: "sand", part: "member" },
    mass(0.03, 0.02),
  ], [
    t("Body, authored for 20 mm: the sand bed is one 0.40 m block, footprints are below 20 mm in depth and left out; the ripple fields are typified, every second crest kept and widened to about 50 mm; the four tapes stay 50 mm sheets; the buried corner anchors are left out.", "Körper, für 20 mm gebaut: das Sandbett ist ein 0,40-m-Block, Fußabdrücke liegen in der Tiefe unter 20 mm und entfallen; die Rippelfelder sind typisiert, jeder zweite Kamm bleibt und ist auf etwa 50 mm verbreitert; die vier Bänder bleiben 50-mm-Blätter; die vergrabenen Eckanker entfallen."),
    t("Thermal: the block carries the surface region with its top. Structure: the block is the member.", "Thermisch: der Block trägt die Flächenregion mit seiner Oberseite. Tragwerk: der Block ist das Bauteil."),
  ]);
  const ground = subsoil(1.5);
  representations["100"] = representation("100", pens(0.18, 0.13, 0.1, 0.35), {
    elevation: [bed(TONE.sand), ground.elevation],
    front: [frontBed(TONE.sand), ground.front],
    plan: [
      poly("sand-bed", "sand", "body", 2, true, TONE.sand, fullRing, true, { region: "sand-surface", material: "sand-quartz" }),
      ...fields.flatMap((field) => Array.from({ length: field.count / 2 }, (_, k) => poly(`${field.id}-${k + 1}`, "ripples", "texture", 3, false, TONE.tread, [[field.x + 2 * k * WAVE, field.z0 + 0.1], [field.x + 2 * k * WAVE, field.z1 - 0.1]], false, { material: "sand-quartz" }))),
      ...tapes.map((q) => planRect(q, "sand", "detail", 4, TONE.tape, { material: "tape-webbing" })),
    ],
  }, {
    silhouette: t("Plan: sand rectangle 26 x 18 m with the court of four tapes. Side and front: one 0.40 m band in the subsoil.", "Grundriss: Sandrechteck 26 x 18 m mit dem Feld aus vier Bändern. Seite und Ansicht: ein 0,40-m-Band im Untergrund."),
    retained: t("The four tapes at 50 mm and the four ripple fields with every second crest.", "Die vier Bänder mit 50 mm und die vier Rippelfelder mit jedem zweiten Kamm."),
    merged: t("Loose top layer and base are one band; pairs of crests are one stroke.", "Lockere Deckschicht und Unterlage sind ein Band; je zwei Kämme sind ein Strich."),
    omitted: t("Footprints, corner anchors, drainage.", "Fußabdrücke, Eckanker, Drainage."),
    thinElements: t("Tapes are 0.5 mm filled strips; crests are 0.1 mm strokes 1.8 mm apart.", "Die Bänder sind 0,5 mm breite gefüllte Streifen; die Kämme sind 0,1-mm-Striche im Abstand von 1,8 mm."),
    hatching: t("None.", "Keine."),
    styles: t("Light sand, dark tapes.", "Heller Sand, dunkle Bänder."),
    overlays: t("Thermal colours bind to the sand surface.", "Thermische Farben binden an die Sandoberfläche."),
  });
}

{
  const body = [
    box(SAND, "sand-bed", "sand-quartz", "body", TONE.sand, [-HALF_X, HALF_X], [-DEPTH, 0], [-HALF_Z, HALF_Z]),
    plate(SAND, "court-tapes", "tape-webbing", "detail", TONE.tape, ring(-8, 8, -4, 4), [ring(-7.95, 7.95, -3.95, 3.95)], [0, TAPE], { sheet: true }),
  ];
  volumes["200"] = volume("200", body, thermalOf(body), [
    { id: "m-sand", of: "sand-bed", member: "sand", part: "member" },
    mass(0.05, 0.03),
  ], [
    t("Body, authored for 40 mm: the sand bed as one block and the four 50 mm tapes joined into one frame around the court; all relief is left out.", "Körper, für 40 mm gebaut: das Sandbett als ein Block und die vier 50-mm-Bänder zu einem Rahmen um das Feld verbunden; jedes Relief entfällt."),
    t("Thermal: the block carries the surface region. Structure: the block is the member.", "Thermisch: der Block trägt die Flächenregion. Tragwerk: der Block ist das Bauteil."),
  ]);
  const ground = subsoil(2);
  representations["200"] = representation("200", pens(0.18, 0.13, null, 0.25), {
    elevation: [bed(TONE.sand), ground.elevation],
    front: [frontBed(TONE.sand), ground.front],
    plan: [
      poly("sand-bed", "sand", "body", 2, true, TONE.sand, fullRing, true, { region: "sand-surface", material: "sand-quartz" }),
      ...tapes.map((q) => planRect(q, "sand", "detail", 4, TONE.tape, { material: "tape-webbing" })),
    ],
  }, {
    silhouette: t("Plan: sand rectangle with the court of four tapes. Side and front: one band.", "Grundriss: Sandrechteck mit dem Feld aus vier Bändern. Seite und Ansicht: ein Band."),
    retained: t("The four tapes.", "Die vier Bänder."),
    merged: t("The bed is one band.", "Das Bett ist ein Band."),
    omitted: t("Ripples, footprints, anchors.", "Rippel, Fußabdrücke, Anker."),
    thinElements: t("Tapes are 0.25 mm strips with a 0.13 mm outline and print to 1:350.", "Die Bänder sind 0,25-mm-Streifen mit 0,13-mm-Kontur und drucken bis 1:350."),
    hatching: t("None.", "Keine."),
    styles: t("Light sand, dark tapes.", "Heller Sand, dunkle Bänder."),
    overlays: t("Thermal colours bind to the sand surface.", "Thermische Farben binden an die Sandoberfläche."),
  });
}

{
  const body = [
    box(SAND, "sand-bed", "sand-quartz", "body", TONE.sand, [-HALF_X, HALF_X], [-DEPTH, 0], [-HALF_Z, HALF_Z]),
    ...tapes.map((q) => JSON.parse(JSON.stringify(tape(q, { texture: true, sheet: undefined }))) as Json),
  ];
  volumes["500"] = volume("500", body, thermalOf(body), [
    { id: "m-sand", of: "sand-bed", member: "sand", part: "member" },
    mass(0.1, 0.06),
  ], [
    t("Body, authored for 100 mm: the sand bed as one block; the four tapes remain as texture sheets because the 1:500 plan draws the court as a stroked rectangle.", "Körper, für 100 mm gebaut: das Sandbett als ein Block; die vier Bänder bleiben als Texturblätter, weil der Grundriss 1:500 das Feld als Rechteckstrich zeichnet."),
    t("Thermal: the block carries the surface region. Structure: the block is the member.", "Thermisch: der Block trägt die Flächenregion. Tragwerk: der Block ist das Bauteil."),
  ]);
  const ground = subsoil(4);
  representations["500"] = representation("500", pens(0.18, null, 0.1, 0.18), {
    elevation: [bed(TONE.sand), ground.elevation],
    front: [frontBed(TONE.sand), ground.front],
    plan: [
      poly("sand-bed", "sand", "body", 2, true, TONE.sand, fullRing, true, { region: "sand-surface", material: "sand-quartz" }),
      poly("court-tapes", "sand", "texture", 4, false, TONE.tape, ring(-7.975, 7.975, -3.975, 3.975), true, { material: "tape-webbing" }),
    ],
  }, {
    silhouette: t("Plan: sand rectangle of 52 x 36 mm with the court as a 32 x 16 mm outline. Side and front: one band of 0.8 mm.", "Grundriss: Sandrechteck von 52 x 36 mm mit dem Feld als Umriss von 32 x 16 mm. Seite und Ansicht: ein Band von 0,8 mm."),
    retained: t("The court outline.", "Der Feldumriss."),
    merged: t("The four tapes are one rectangle stroke.", "Die vier Bänder sind ein Rechteckstrich."),
    omitted: t("All relief.", "Jedes Relief."),
    thinElements: t("The 50 mm tapes are one 0.1 mm stroke on their centre line.", "Die 50-mm-Bänder sind ein 0,1-mm-Strich auf ihrer Mittellinie."),
    hatching: t("None.", "Keine."),
    styles: t("Light sand, dark outline.", "Heller Sand, dunkler Umriss."),
    overlays: t("Thermal colours bind to the sand surface.", "Thermische Farben binden an die Sandoberfläche."),
  });
}

const CONTACTS = corners.map(({ id }) => `bearing-${id}`);
const bind = (sunlit: number, wettedness?: number): Json => ({ regions: { "sand-surface": { exposedFraction: 1, sunlitFraction: sunlit, ...(wettedness === undefined ? {} : { wettedness }) } }, emitters: {} });
const load = (id: string, title: Text, x: number, z: number): Json => ({ id, kind: "occupant", title, bone: "sand", x: r(x - SAND.x), y: r(-SAND.y), z, fxN: 0, fyN: -785, source: "authored-estimate", reference: "en-1991-1-1" });
const pose = (id: string, title: Text, description: Text, tread: number, rims: number, thermal: Json, loads: Json[] = []): Json => ({ id, title, description, bones: tread === 0 && rims === 0 ? {} : { tread: { dy: tread }, rims: { dy: rims } }, ground: "authored", contacts: CONTACTS, thermal, loads });
const spans = (durationS: number): Json[] => CONTACTS.map((id) => ({ anchor: id, fromS: 0, toS: durationS }));
const PLAYED: [number, number] = [-LOOSE, r(-RIM_REST + RIM_UP)];
const SETTLED: [number, number] = [-0.012, r(-RIM_REST + 0.003)];

const anchors: Json[] = [
  ...corners.map(({ id, sx, sz }) => anchor(SAND, `bearing-${id}`, "contact", (sx * HALF_X) / 2, -DEPTH, (sz * HALF_Z) / 2, t(`Bearing of the ${id.endsWith("left") ? "left" : "right"} quarter of half ${id[0]!.toUpperCase()} on the subsoil`, `Auflager des ${id.endsWith("left") ? "linken" : "rechten"} Viertels der Hälfte ${id[0]!.toUpperCase()} auf dem Untergrund`), { support: "contact", normalDeg: 90, footprintLengthM: HALF_X, footprintWidthM: HALF_Z, frictionCoefficient: 0.6 })),
  anchor(SAND, "court-centre", "attachment", 0, 0, 0, t("Centre of the court on the sand surface under the net", "Feldmitte auf der Sandoberfläche unter dem Netz")),
  ...SIDES.flatMap(([s, sx]) => HANDS.map(([hand, sz]) => anchor(SAND, `corner-${s}-${hand}`, "attachment", sx * 8, 0, sz * 4, t(`Outer corner of the court, half ${s.toUpperCase()}, ${hand}: the tapes meet and the buried anchor holds them`, `Äußere Feldecke, Hälfte ${s.toUpperCase()}, ${side(hand)}: die Bänder treffen sich und der vergrabene Anker hält sie`)))),
  ...HANDS.map(([hand, sz]) => anchor(SAND, `centre-line-${hand}`, "attachment", 0, 0, sz * 4, t(`Net axis at the outer edge of the ${hand} side tape (the beach court has no centre line)`, `Netzachse an der Außenkante des ${hand === "left" ? "linken" : "rechten"} Seitenbands (das Beachfeld hat keine Mittellinie)`))),
  ...HANDS.map(([hand, sz]) => anchor(SAND, `net-post-socket-${hand}`, "attachment", 0, 0, sz * POST_Z, t(`Centre of the ${hand} net post on the net axis, 1 m outside the side tape`, `Mitte des ${hand === "left" ? "linken" : "rechten"} Netzpfostens auf der Netzachse, 1 m außerhalb des Seitenbands`))),
  ...SIDES.flatMap(([s, sx]) => HANDS.map(([hand, sz]) => anchor(SAND, `free-zone-${s}-${hand}`, "attachment", sx * HALF_X, 0, sz * HALF_Z, t(`Corner of the free zone, half ${s.toUpperCase()}, ${hand}: 5 m outside the tapes`, `Ecke der Freizone, Hälfte ${s.toUpperCase()}, ${side(hand)}: 5 m außerhalb der Bänder`)))),
  ...SIDES.map(([s, sx]) => anchor(SAND, `service-zone-${s}`, "attachment", sx * 8, 0, 0, t(`Middle of the end tape of half ${s.toUpperCase()}: front edge of the 8 m wide service zone`, `Mitte des Grundbands der Hälfte ${s.toUpperCase()}: Vorderkante der 8 m breiten Aufschlagzone`))),
];

const players = [
  load("player-a-defender", t("Defender of team A standing, 80 kg", "Abwehrspieler von Team A stehend, 80 kg"), 5, -1),
  load("player-a-blocker", t("Blocker of team A at the net, 80 kg", "Blockspieler von Team A am Netz, 80 kg"), 0.9, 1.2),
  load("player-b-defender", t("Defender of team B standing, 80 kg", "Abwehrspieler von Team B stehend, 80 kg"), -5.2, 1.3),
  load("player-b-server", t("Server of team B behind the end tape, 80 kg", "Aufschläger von Team B hinter dem Grundband, 80 kg"), -9.5, 1.8),
];
const DRY = bind(1);

const asset: Json = {
  id: "beach-volleyball-court",
  category: "objects",
  title: t("Beach Volleyball Court", "Beachvolleyballfeld"),
  summary: t(
    "The beach volleyball playing area of FIVB world competitions: the 16 x 8 m court in a 26 x 18 m sand rectangle with a free zone of 5 m all round, on a levelled bed of fine washed quartz sand 0.40 m deep. The court is marked by four 50 mm boundary tapes of dark blue webbing lying on the sand, held at the corners by elastic cords to buried anchor plates; there is no centre line. At 1:50 the sand carries the relief of play, 24 footprints with their rims where both teams serve, pass, set, block and land, and wind ripples in the untrodden corners; the states raked, played and settled and the clips sand-settle and wind-ripple move it. Anchors give the corners, the net axis at the side tapes, the post positions 1 m outside them and the free-zone corners, so players, net and ball align to it. The net and posts are the separate asset volleyball-net-system.",
    "Die Beachvolleyball-Spielfläche der FIVB-Weltwettbewerbe: das Feld 16 x 8 m in einem Sandrechteck von 26 x 18 m mit einer Freizone von 5 m ringsum, auf einem eingeebneten Bett aus feinem gewaschenem Quarzsand von 0,40 m Tiefe. Das Feld ist mit vier 50 mm breiten Begrenzungsbändern aus dunkelblauem Gurtband markiert, die auf dem Sand liegen und an den Ecken von Gummileinen an vergrabenen Ankerplatten gehalten werden; eine Mittellinie gibt es nicht. Bei 1:50 trägt der Sand das Relief des Spiels, 24 Fußabdrücke mit ihren Wülsten, wo beide Teams aufschlagen, annehmen, zuspielen, blocken und landen, und Windrippel in den unbetretenen Ecken; die Zustände geharkt, bespielt und gesetzt und die Clips sand-settle und wind-ripple bewegen es. Anker geben die Ecken, die Netzachse an den Seitenbändern, die Pfostenpositionen 1 m außerhalb davon und die Ecken der Freizone an, damit Spieler, Netz und Ball sich daran ausrichten. Netz und Pfosten sind das eigene Asset volleyball-net-system.",
  ),
  tags: [
    { id: "sport", title: t("sport", "Sport") },
    { id: "volleyball", title: t("volleyball", "Volleyball") },
    { id: "beach-volleyball", title: t("beach volleyball", "Beachvolleyball") },
    { id: "court", title: t("court", "Spielfeld") },
    { id: "sand", title: t("sand", "Sand") },
    { id: "outdoor", title: t("outdoor", "Außenbereich") },
    { id: "fivb", title: t("FIVB", "FIVB") },
  ],
  provenance: {
    author: "Semio staffage content (volleyball wave, Fable 5.2)",
    method: "handcrafted",
    created: "2026-11-30",
    references: [
      { id: "fivb-beach-rules-2025", citation: "Fédération Internationale de Volleyball (2024). Official Beach Volleyball Rules 2025-2028, Rule 1 Playing Area: 1.1 dimensions (court 16 x 8 m, free zone at least 3 m, for FIVB world and official competitions 5 to 6 m), 1.2 playing surface (levelled sand, at least 40 cm deep, fine loosely compacted grains, no stones or shells), 1.3 lines (5 cm wide ribbons of resistant material in a colour contrasting with the sand, no centre line); Rule 2.5 posts 0.70 to 1.00 m outside the side lines.", url: "https://www.fivb.com/beach-volleyball/the-game/official-beach-volleyball-rules/" },
      { id: "incropera-2018", citation: "Bergman, T. L., Lavine, A. S., Incropera, F. P., DeWitt, D. P. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley, Table A.3 (sand: 1515 kg/m3, 0.27 W/(m K), 800 J/(kg K))." },
      { id: "bagnold-1941", citation: "Bagnold, R. A. (1941). The Physics of Blown Sand and Desert Dunes. Methuen, London (impact ripples of fine to medium sand: wavelengths of some centimetres to decimetres, heights of millimetres, migrating downwind)." },
      { id: "en-1991-1-1", citation: "EN 1991-1-1:2002 Eurocode 1: Actions on structures - Part 1-1 (densities of stored materials, sand 14 to 19 kN/m3; body weight of a person as an authored point load)." },
    ],
    notes: t(
      `Frame: x along the court (half A at +x, half B at -x), z across it (left is +), the levelled sand surface is y = 0 and the bed reaches down to y = -0.40 m; the net axis is x = 0. Tapes per FIVB Rule 1.3 lie inside the 16 x 8 m they bound. Sand: washed quartz sand of 0.5 to 1 mm, dry bulk density 1515 kg/m3, ${SAND_KG} kg in 187.2 m3. The relief is authored, not measured: barefoot prints of 27 x 10 cm pressed 30 mm into the loose top layer with a 6 mm rim, slumping to 12 mm when the dry sand settles; wind ripples after Bagnold with 90 mm wavelength and 8 mm height. The wind blows along +x. Posts stand 1 m outside the side tapes, the outer limit of Rule 2.5; their ground sleeves belong to volleyball-net-system. All material parameters are literature values or authored estimates.`,
      `Achsen: x längs des Feldes (Hälfte A bei +x, Hälfte B bei -x), z quer dazu (links ist +), die eingeebnete Sandoberfläche ist y = 0 und das Bett reicht bis y = -0,40 m; die Netzachse ist x = 0. Die Bänder liegen nach FIVB-Regel 1.3 innerhalb der 16 x 8 m, die sie begrenzen. Sand: gewaschener Quarzsand 0,5 bis 1 mm, trockene Schüttdichte 1515 kg/m3, ${SAND_KG} kg in 187,2 m3. Das Relief ist entworfen, nicht gemessen: Barfußabdrücke von 27 x 10 cm, 30 mm in die lockere Deckschicht gedrückt, mit 6 mm Wulst, die auf 12 mm zusammensacken, wenn der trockene Sand sich setzt; Windrippel nach Bagnold mit 90 mm Wellenlänge und 8 mm Höhe. Der Wind weht in Richtung +x. Die Pfosten stehen 1 m außerhalb der Seitenbänder, der äußeren Grenze der Regel 2.5; ihre Bodenhülsen gehören zu volleyball-net-system. Alle Materialwerte sind Literaturwerte oder Schätzwerte.`,
    ),
  },
  dimensions: { heightM: r(DEPTH + CREST), widthM: 2 * HALF_X, depthM: 2 * HALF_Z, massKg: SAND_KG },
  materials: [
    { id: "sand-quartz", title: t("Washed quartz sand 0.5 to 1 mm, dry and loose, pale beige", "Gewaschener Quarzsand 0,5 bis 1 mm, trocken und locker, hellbeige"), emissivity: 0.9, solarAbsorptivity: 0.6, densityKgM3: DENSITY.sand, conductivityWmK: 0.27, specificHeatJKgK: 800, elasticModulusPa: 40000000, strengthPa: 100000, source: "literature", reference: "incropera-2018" },
    { id: "tape-webbing", title: t("Boundary tape: PVC-coated polyester webbing 50 x 2 mm, blue", "Begrenzungsband: PVC-beschichtetes Polyester-Gurtband 50 x 2 mm, blau"), emissivity: 0.9, solarAbsorptivity: 0.85, densityKgM3: DENSITY.tape, conductivityWmK: 0.2, specificHeatJKgK: 1300, source: "authored-estimate", reference: "fivb-beach-rules-2025" },
    { id: "elastic-cord", title: t("Elastic shock cord 8 mm, polyester sheath", "Gummileine 8 mm, Polyestermantel"), emissivity: 0.9, solarAbsorptivity: 0.8, densityKgM3: 1100, conductivityWmK: 0.2, specificHeatJKgK: 1500, source: "authored-estimate", reference: "fivb-beach-rules-2025" },
    { id: "hdpe-anchor", title: t("Buried anchor plate, HDPE 200 x 200 x 10 mm", "Vergrabene Ankerplatte, HDPE 200 x 200 x 10 mm"), emissivity: 0.9, solarAbsorptivity: 0.8, densityKgM3: 950, conductivityWmK: 0.45, specificHeatJKgK: 1900, source: "authored-estimate", reference: "fivb-beach-rules-2025" },
  ],
  rig: {
    kind: "structural",
    root: "subsoil",
    bones: [
      { id: "subsoil", parent: null, title: t("Subsoil reference at the level of the sand surface on the net axis", "Untergrundbezug auf Höhe der Sandoberfläche auf der Netzachse"), x: 0, y: 0, angleDeg: 0, lengthM: 0, joint: { type: "fixed" } },
      { id: "sand", parent: "subsoil", title: t("Sand bed, along its mid-depth from the end of the free zone behind half B to the end behind half A", "Sandbett, entlang seiner halben Tiefe vom Ende der Freizone hinter Hälfte B bis zum Ende hinter Hälfte A"), x: SAND.x, y: SAND.y, angleDeg: 0, lengthM: 2 * HALF_X, joint: { type: "fixed" }, mass: { kg: SAND_KG, comX: HALF_X, comY: 0, distribution: "uniform", source: "literature", reference: "incropera-2018" }, section: { areaM2: r(2 * HALF_Z * DEPTH), secondMomentM4: r((2 * HALF_Z * DEPTH ** 3) / 12), extremeFibreM: DEPTH / 2, material: "sand-quartz", title: t("Sand bed 18 x 0.40 m", "Sandbett 18 x 0,40 m") } },
      { id: "tread", parent: "sand", title: t("Footprint treads: plugs of the loose top layer, flush when raked, pressed down by the feet", "Trittflächen der Fußabdrücke: Pfropfen der lockeren Deckschicht, geharkt bündig, von den Füßen eingedrückt"), x: HALF_X, y: DEPTH / 2, angleDeg: 0, lengthM: 0, joint: { type: "prismatic", axisDeg: 90, minM: -LOOSE, maxM: 0 } },
      { id: "rims", parent: "sand", title: t("Footprint rims: the sand displaced by the feet, under the surface when raked, heaped up around the prints when played", "Wülste der Fußabdrücke: der von den Füßen verdrängte Sand, geharkt unter der Oberfläche, bespielt um die Abdrücke aufgeworfen"), x: HALF_X, y: r(DEPTH / 2 + RIM_REST), angleDeg: 0, lengthM: 0, joint: { type: "prismatic", axisDeg: 90, minM: 0, maxM: PLAYED[1] } },
      { id: "ripples", parent: "sand", title: t("Wind ripple fields, migrating downwind along +x by one wavelength", "Windrippelfelder, die mit dem Wind entlang +x um eine Wellenlänge wandern"), x: HALF_X, y: DEPTH / 2, angleDeg: 0, lengthM: 0, joint: { type: "prismatic", axisDeg: 0, minM: 0, maxM: WAVE } },
    ],
  },
  anchors,
  representations,
  symbols: [],
  poses: [
    pose("played", t("Played in", "Bespielt"), t("After a set in the afternoon sun: 24 footprints 30 mm deep with fresh 6 mm rims where the players stood, jumped and landed, dry sand at full sun.", "Nach einem Satz in der Nachmittagssonne: 24 Fußabdrücke von 30 mm Tiefe mit frischen 6-mm-Wülsten, wo die Spieler standen, sprangen und landeten, trockener Sand in voller Sonne."), PLAYED[0], PLAYED[1], DRY),
    pose("raked", t("Raked level", "Eben geharkt"), t("The court crew has raked and levelled the sand between matches: no footprints, the tapes straightened, only the wind ripples in the corners remain.", "Die Platzmannschaft hat den Sand zwischen den Spielen geharkt und eingeebnet: keine Fußabdrücke, die Bänder gerichtet, nur die Windrippel in den Ecken bleiben."), 0, 0, DRY),
    pose("settled", t("Footprints settled", "Abdrücke gesetzt"), t("Some minutes after play the dry sand has slumped to its angle of repose: the prints are shallow 12 mm hollows, the rims nearly flat.", "Einige Minuten nach dem Spiel ist der trockene Sand auf seinen Böschungswinkel nachgerutscht: die Abdrücke sind flache 12-mm-Mulden, die Wülste fast eben."), SETTLED[0], SETTLED[1], DRY),
    pose("match-play", t("Two teams on the sand", "Zwei Teams im Sand"), t("Four players of 80 kg stand on the played-in sand: blocker and defender of team A, defender and server of team B.", "Vier Spieler von 80 kg stehen im bespielten Sand: Block- und Abwehrspieler von Team A, Abwehrspieler und Aufschläger von Team B."), PLAYED[0], PLAYED[1], DRY, players),
    pose("watered", t("Watered and raked", "Gewässert und geharkt"), t("Before a midday match the raked sand is sprinkled to cool it for bare feet: the wet surface evaporates in full sun.", "Vor einem Mittagsspiel wird der geharkte Sand beregnet, um ihn für bloße Füße zu kühlen: die nasse Oberfläche verdunstet in voller Sonne."), 0, 0, bind(1, 0.8)),
  ],
  clips: [
    {
      id: "wind-ripple", title: t("Wind ripples migrating", "Windrippel wandern"), description: t("A steady sea breeze drives the ripple fields downwind by one 90 mm wavelength in 45 seconds; the pattern repeats, so the loop is seamless.", "Eine stetige Seebrise treibt die Rippelfelder in 45 Sekunden um eine Wellenlänge von 90 mm mit dem Wind; das Muster wiederholt sich, die Schleife ist nahtlos."),
      durationS: 45, fps: 10, loop: true, rootMotion: "none",
      keys: [{ t: 0, pose: "played", ease: "linear" }, { t: 44.99, pose: "played", ease: "linear", bones: { tread: { dy: PLAYED[0] }, rims: { dy: PLAYED[1] }, ripples: { dx: WAVE } } }],
      contacts: spans(45),
      phases: [{ id: "migration", fromS: 0, toS: 45, title: t("Crests creep downwind", "Kämme kriechen mit dem Wind") }],
      events: [{ t: 0, kind: "motion", title: t("Saltating grains move the crests", "Springende Körner bewegen die Kämme") }],
      tracks: [],
    },
    {
      id: "sand-settle", title: t("Footprints settling", "Abdrücke setzen sich"), description: t("Four minutes after the rally the steep walls of the dry footprints slump: the prints fill from 30 to 12 mm and the rims flatten from 6 to 3 mm.", "Vier Minuten nach dem Ballwechsel rutschen die steilen Wände der trockenen Abdrücke nach: die Abdrücke füllen sich von 30 auf 12 mm und die Wülste flachen von 6 auf 3 mm ab."),
      durationS: 240, fps: 2, loop: false, rootMotion: "none",
      keys: [{ t: 0, pose: "played", ease: "out" }, { t: 240, pose: "settled", ease: "linear" }],
      contacts: spans(240),
      phases: [
        { id: "slump", fromS: 0, toS: 90, title: t("Walls slump", "Wände rutschen nach") },
        { id: "creep", fromS: 90, toS: 240, title: t("Grains creep, wind fills in", "Körner kriechen, Wind füllt auf") },
      ],
      events: [{ t: 90, kind: "motion", title: t("Angle of repose reached", "Böschungswinkel erreicht") }],
      tracks: [],
    },
  ],
  thermal: {
    environment: { airTempC: 32, meanRadiantTempC: 36, skyTempC: 21, groundTempC: 50, relativeHumidity: 0.4, windMS: 1.5, windDirectionDeg: 0, solarWM2: 850, diffuseFraction: 0.12, pressurePa: 101325 },
    referenceEnvironment: "summer-hot-sun",
    passengers: [],
    operating: [],
    regions: [
      { id: "sand-surface", title: t("Sand surface of the playing area with its tapes", "Sandoberfläche der Spielfläche mit ihren Bändern"), kind: "surface", model: "passive", material: "sand-quartz", areaM2: 4 * HALF_X * HALF_Z, characteristicLengthM: 2 * HALF_Z, geometry: "horizontal-plate-up", skyViewFactor: 1, layers: [layer("sand-bed", t("Dry quartz sand, 0.40 m", "Trockener Quarzsand, 0,40 m"), "masonry", "sand-quartz", DEPTH, 0.27, DENSITY.sand, 800, "incropera-2018")], heatCapacityJM2K: 121200, ratedPowerW: 0, ratedPowerBasis: "passive", source: "authored-estimate", reference: "incropera-2018" },
    ],
    emitters: [],
    assumptions: [
      t("The sand is one passive horizontal surface under the open sky: solar gain at an absorptivity of 0.6, long-wave exchange with the clear sky, forced convection from the breeze, conduction into the dry bed; the daily heat wave reaches about 0.10 m, so the surface carries the heat capacity of that depth. Dry beach sand in full sun reaches 55 to 60 °C, which is why courts are watered.", "Der Sand ist eine passive waagrechte Fläche unter freiem Himmel: Solargewinn bei einer Absorption von 0,6, langwelliger Austausch mit dem klaren Himmel, erzwungene Konvektion durch die Brise, Leitung in das trockene Bett; die Tageswelle reicht etwa 0,10 m tief, die Oberfläche trägt daher die Wärmekapazität dieser Tiefe. Trockener Strandsand erreicht in voller Sonne 55 bis 60 °C, weshalb Felder gewässert werden."),
      t("Tapes, footprints, rims and ripples are counted with the sand surface; the faces to the subsoil are interfaces, not surfaces.", "Bänder, Abdrücke, Wülste und Rippel zählen zur Sandoberfläche; die Flächen zum Untergrund sind Grenzflächen, keine Oberflächen."),
    ],
  },
  structure: {
    gravityMS2: 9.80665,
    dynamics: "quasi-static",
    supports: [],
    assumptions: [
      t("The sand bed is idealised as one rigid block bearing on four contact quarters on the subsoil; the local yielding of loose sand under a foot is shown by the tread and rim bones, not solved. Player loads are standing weights of 785 N for 80 kg.", "Das Sandbett ist als ein starrer Block auf vier Kontaktvierteln auf dem Untergrund idealisiert; das örtliche Nachgeben des lockeren Sands unter einem Fuß zeigen die Knochen tread und rims, es wird nicht berechnet. Spielerlasten sind Standgewichte von 785 N für 80 kg."),
      t("Dead load from volume and dry bulk density, 606 kg/m2; treads, rims and ripples are parts of the same sand and carry no mass of their own.", "Eigengewicht aus Volumen und trockener Schüttdichte, 606 kg/m2; Abdrücke, Wülste und Rippel sind Teile desselben Sands und tragen keine eigene Masse."),
    ],
    clinical: false,
  },
  volumes,
  presentation: { defaultPose: "played", defaultClip: "wind-ripple", defaultScale: 200 },
  exports: EXPORTS,
  completion: "authored",
};

save("🪑️objects", asset);
