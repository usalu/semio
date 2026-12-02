/** 🏐️ The pose designs of the beach volleyball player (right-handed, facing the net along +x): named poses and the key poses of the clips.
 * Heights are above the sand surface; a standing hip is at 0.975 m, a shoulder 0.54 m above the hip, the arm reaches 0.67 m to the palm.
 * @see ./dsl.ts — the design language @see ./clips.ts — the timing */
import { CUPPED, FIST, KNUCKLES, ONE, OPEN, TWO, mirror, tx, type Design, type Foot, type Grip, type Hand, type V3 } from "./dsl.ts";

const feet = (l: Foot, r: Foot) => ({ l, r });
const pair = (x: number, half: number, toe: number) => feet({ flat: [x, half, toe] }, { flat: [x, -half, toe] });
const both = (h: Hand) => ({ l: h, r: h });
const hang: Hand = { to: [0.06, -0.63, 0], elbow: [-0.02, -0.33, -0.03], palm: [0, 0, 1] };
const guard: Hand = { to: [0.36, -0.33, 0.07], elbow: [0.1, -0.27, -0.08], palm: [0.2, 0.5, 0.8] };
/** 🤲️ Both hands joined on the midline: the forearm platform, its hands at (ahead, up) of the shoulders. */
const platform = (ahead: number, up: number, fingers: V3): { l: Hand; r: Hand } => both({ to: [ahead, up, 0.163], elbow: [ahead * 0.52, up * 0.52 - 0.02, 0.1], palm: [0, 0.45, 0.9], fingers });
const HALF = 0.086;
/** 🦶️ The ball-of-foot point of a flat foot placement (to rise onto the toes where the foot stood). */
const ballOf = (side: "l" | "r", x: number, z: number, toe: number): [number, number] => { const t = ((side === "l" ? toe : -toe) * Math.PI) / 180; return [Math.round((x + HALF * Math.cos(t)) * 1000) / 1000, Math.round((z + HALF * Math.sin(t)) * 1000) / 1000]; };
const onToes = (side: "l" | "r", x: number, z: number, toe: number, heel: number): Foot => ({ ball: [...ballOf(side, x, z, toe), heel, toe] });

//#region 🧍️Standing, ready, moving
const standing: Design = {
  id: "standing", title: tx("Standing", "Stehen"), description: tx("Upright between rallies, arms hanging, the soles sunk into the sand.", "Aufrecht zwischen den Ballwechseln, die Arme hängen, die Sohlen im Sand eingesunken."),
  hip: 0.972, pelvis: [0], trunk: [0, 0, 0, 0], feet: pair(0.02, 0.14, 8), hands: both({ hang: [2, 10] }), met: 1.8, breathing: "rest",
};
const ready: Design = {
  id: "ready", title: tx("Ready stance", "Bereitschaftsstellung"), description: tx("The wide, low stance of the sand game: feet wider than the shoulders, knees and hips bent, weight on the balls of the feet, arms loose in front.", "Die breite, tiefe Stellung des Sandspiels: Füsse breiter als die Schultern, Knie und Hüfte gebeugt, Gewicht auf den Fussballen, Arme locker vor dem Körper."),
  hip: 0.8, pelvis: [-26], trunk: [-8, -4, 14, 10], feet: pair(0.1, 0.36, 16), hands: both(guard), met: 4, breathing: "play",
};
const shuffle = (id: string, en: string, de: string, hip: number, l: Foot, r: Foot): Design => ({ ...ready, id, key: true, title: tx(en, de), description: tx(`Key pose of the shuffle to the left: ${en.toLowerCase()}.`, `Schlüsselpose des Nachstellschritts nach links: ${de}.`), hip, feet: feet(l, r), met: 7 });
const shuffles: Design[] = [
  shuffle("shuffle-wide", "Lead foot planted wide, trail foot pushes", "Führfuss breit aufgesetzt, Nachstellfuss drückt ab", 0.8, { flat: [0.1, 0.4, 16] }, { ball: [0.183, -0.424, 22, 16] }),
  shuffle("shuffle-close", "Trail foot closes above the sand", "Nachstellfuss schliesst über dem Sand", 0.84, { flat: [0.1, 0.275, 16] }, { ball: [0.183, -0.299, 20, 16], y: 0.05 }),
  shuffle("shuffle-narrow", "Feet together, lead foot lifts", "Füsse zusammen, Führfuss hebt ab", 0.86, { ball: [0.183, 0.174, 22, 16] }, { flat: [0.1, -0.15, 16] }),
  shuffle("shuffle-reach", "Lead foot reaches out above the sand", "Führfuss greift über dem Sand aus", 0.83, { ball: [0.183, 0.299, 8, 16], y: 0.05 }, { flat: [0.1, -0.275, 16] }),
];
const walkContactL: Design = {
  id: "walk-contact-l", key: true, title: tx("Walk, left foot lands", "Gang, linker Fuss setzt auf"), description: tx("Key pose of the walk in sand: the left foot lands ahead, the right pushes off its ball, the arms swing against the legs.", "Schlüsselpose des Gangs im Sand: der linke Fuss setzt vorn auf, der rechte drückt vom Ballen ab, die Arme schwingen gegengleich."),
  hip: 0.915, pelvis: [-3], trunk: [-2, 0, 2, 0], turn: [6], feet: feet({ flat: [0.38, 0.09, 6] }, { ball: [-0.32, -0.09, 40, 6] }),
  hands: { l: { to: [-0.14, -0.61, 0], palm: [0, 0, 1] }, r: { to: [0.2, -0.59, 0.02], elbow: [0.04, -0.33, -0.03], palm: [0, 0, 1] } }, met: 3.5, breathing: "rest",
};
const walkMidL: Design = {
  id: "walk-mid-l", key: true, title: tx("Walk, left midstance", "Gang, linke Standphase"), description: tx("Key pose of the walk in sand: the body passes over the left foot, the right leg swings through.", "Schlüsselpose des Gangs im Sand: der Körper geht über den linken Fuss, das rechte Bein schwingt durch."),
  hip: 0.965, pelvis: [-2], trunk: [-2, 0, 2, 0], feet: feet({ flat: [0.03, 0.09, 6] }, { air: [24, -58, 4] }), hands: { l: { to: [0.05, -0.64, 0], palm: [0, 0, 1] }, r: { to: [0.04, -0.64, 0], palm: [0, 0, 1] } }, met: 3.5, breathing: "rest",
};
const walks: Design[] = [walkContactL, walkMidL,
  mirror(walkContactL, "walk-contact-r", tx("Walk, right foot lands", "Gang, rechter Fuss setzt auf"), tx("Key pose of the walk in sand: the right foot lands ahead, the left pushes off its ball.", "Schlüsselpose des Gangs im Sand: der rechte Fuss setzt vorn auf, der linke drückt vom Ballen ab.")),
  mirror(walkMidL, "walk-mid-r", tx("Walk, right midstance", "Gang, rechte Standphase"), tx("Key pose of the walk in sand: the body passes over the right foot, the left leg swings through.", "Schlüsselpose des Gangs im Sand: der Körper geht über den rechten Fuss, das linke Bein schwingt durch.")),
];
//#endregion

//#region 💥️Approach, spike and shots
const key = (id: string, en: string, de: string, den: string, dde: string, rest: Omit<Design, "id" | "title" | "description" | "key">): Design => ({ id, key: true, title: tx(en, de), description: tx(den, dde), ...rest });
const named = (id: string, en: string, de: string, den: string, dde: string, rest: Omit<Design, "id" | "title" | "description" | "key">): Design => ({ id, title: tx(en, de), description: tx(den, dde), ...rest });
const flightLegs = (l: [number, number, number], r: [number, number, number]) => feet({ air: l }, { air: r });
const approach: Design[] = [
  key("approach-step-1", "Approach, first step", "Anlauf, erster Schritt", "The left foot takes the first, short step of the three-step approach; the arms start to swing.", "Der linke Fuss macht den ersten, kurzen Schritt des Dreischrittanlaufs; die Arme beginnen zu schwingen.",
    { hip: 0.9, shift: 0.35, pelvis: [-14], trunk: [-6, -3, 10, 8], feet: feet({ flat: [0.6, 0.1, 4] }, { ball: [-0.12, -0.12, 45, 4] }), hands: both({ to: [0.22, -0.52, 0.02], elbow: [0.04, -0.3, -0.04], palm: [0, 0, 1] }), met: 9, breathing: "play" }),
  key("approach-step-2", "Approach, long second step", "Anlauf, langer zweiter Schritt", "The right foot reaches far and lands flat in the sand, both arms swing back.", "Der rechte Fuss greift weit aus und setzt flach im Sand auf, beide Arme schwingen zurück.",
    { hip: 0.84, shift: 1.05, pelvis: [-24], trunk: [-10, -6, 16, 10], feet: feet({ ball: [0.686, 0.106, 55, 4] }, { flat: [1.48, -0.14, 25] }), hands: both({ to: [-0.28, -0.5, -0.02], palm: [0, 0, 1] }), met: 9, breathing: "play" }),
  key("approach-plant", "Approach, step-close plant", "Anlauf, Stemmschritt", "The left foot closes ahead and turned in, both feet plant flat and the hips open to the hitting side; deep knee bend, arms far back.", "Der linke Fuss schliesst nach vorn und eingedreht, beide Füsse stehen flach und die Hüfte öffnet zur Schlagseite; tiefe Kniebeuge, Arme weit hinten.",
    { hip: 0.76, shift: 1.42, pelvis: [-30, -22], trunk: [-10, -4, 18, 12], turn: [8, 14], feet: feet({ flat: [1.8, 0.16, -28] }, { flat: [1.48, -0.14, 25] }), hands: both({ to: [-0.4, -0.3, -0.06], palm: [0, 0.3, 1] }), met: 10, breathing: "play" }),
  key("spike-takeoff", "Take-off", "Absprung", "Both legs extend through the sand onto the toes while both arms swing up.", "Beide Beine strecken sich durch den Sand bis auf die Zehen, beide Arme schwingen hoch.",
    { hip: 1.03, shift: 1.72, pelvis: [-4, -20], trunk: [2, 4, 12, 10], turn: [0, 14], feet: feet(onToes("l", 1.8, 0.16, -28, 46), onToes("r", 1.48, -0.14, 25, 46)), hands: both({ to: [0.36, 0.36, 0.04], elbow: [0.26, 0.04, -0.06] }), met: 10, breathing: "play" }),
  key("spike-cocked", "Bow and arrow", "Bogenspannung", "Rising: the hitting elbow is drawn back high, the left arm points at the ball, the back arches and the heels kick back.", "Im Steigen: der Schlagellbogen ist hoch zurückgezogen, der linke Arm zeigt zum Ball, der Rücken ist gespannt und die Fersen schlagen nach hinten.",
    { hip: 1.405, shift: 1.78, pelvis: [8, -25], trunk: [8, 8, 10, 6], turn: [-25, 22], feet: flightLegs([10, -75, -30], [-5, -85, -30]), hands: { l: { to: [0.3, 0.52, 0.06], palm: [0.3, -0.2, 0.9] }, r: { to: [-0.08, 0.3, 0.06], elbow: [-0.24, 0.1, -0.14], palm: [0.6, 0.4, 0.6] } }, grip: { r: OPEN }, met: 10, breathing: "play" }),
  named("spike-contact", "Spike, ball contact", "Angriffsschlag, Ballkontakt", "At the top of a 0.50 m jump from sand: the hitting arm is fully extended, the open palm meets the ball slightly ahead of the hitting shoulder, the left arm is pulled down.", "Am höchsten Punkt eines 0,50-m-Sprungs aus dem Sand: der Schlagarm ist ganz gestreckt, die offene Handfläche trifft den Ball leicht vor der Schlagschulter, der linke Arm ist heruntergezogen.",
    { hip: 1.53, shift: 1.84, pelvis: [-4, -5], trunk: [-4, -6, 6, 2], turn: [18], feet: flightLegs([18, -40, -30], [14, -48, -30]), hands: { l: { to: [0.16, -0.22, 0.16], elbow: [-0.04, -0.26, -0.1] }, r: { to: [0.18, 0.63, 0.03], palm: [0.9, -0.35, 0], fingers: [0.3, 0.95, 0] } }, grip: { r: OPEN }, met: 10, breathing: "play" }),
  key("spike-follow", "Follow-through", "Durchschwung", "Falling: the hitting arm swings down across the body, the trunk has snapped forward.", "Im Fallen: der Schlagarm schwingt vor dem Körper nach unten, der Rumpf ist nach vorn geklappt.",
    { hip: 1.405, shift: 1.9, pelvis: [-12, 6], trunk: [-14, -12, 10, 6], turn: [30], feet: flightLegs([22, -30, -25], [20, -36, -25]), hands: { l: { to: [0.05, -0.4, 0.05], elbow: [-0.15, -0.25, -0.1] }, r: { to: [0.38, -0.28, 0.26], palm: [0, -0.8, 0.5] } }, met: 10, breathing: "play" }),
  key("spike-landing", "Landing", "Landung", "Both feet touch the sand on their balls at the same time.", "Beide Füsse berühren den Sand gleichzeitig mit den Ballen.",
    { hip: 1.02, shift: 2, pelvis: [-8], trunk: [-6, -4, 8, 6], feet: feet({ ball: [2.02, 0.15, 50, 6] }, { ball: [2.02, -0.15, 50, 6] }), hands: both({ to: [0.26, -0.42, 0.04], elbow: [0.04, -0.28, -0.06] }), met: 9, breathing: "play" }),
  key("landing-absorb", "Landing absorbed", "Landung abgefangen", "Knees and hips give deep into the soft sand, the arms balance in front.", "Knie und Hüfte geben tief in den weichen Sand nach, die Arme balancieren vorn.",
    { hip: 0.78, shift: 1.84, pelvis: [-30], trunk: [-10, -6, 16, 12], feet: feet({ flat: [1.934, 0.15, 6] }, { flat: [1.934, -0.15, 6] }), hands: both(guard), met: 8, breathing: "play" }),
];
const contactBody = { hip: 1.53, shift: 1.84, feet: flightLegs([18, -40, -30], [14, -48, -30]), met: 10, breathing: "play" as const };
const leftDown: Hand = { to: [0.16, -0.22, 0.16], elbow: [-0.04, -0.26, -0.1] };
const shot = (id: string, en: string, de: string, den: string, dde: string, pelvis: [number, number], turn: number, r: Hand, grip: Grip): Design => named(id, en, de, den, dde, { ...contactBody, pelvis, trunk: [-2, -4, 6, 2], turn: [turn], hands: { l: leftDown, r }, grip: { r: grip } });
const shots: Design[] = [
  shot("tip-contact", "Tip, ball contact", "Lob, Ballkontakt", "At the top of the jump the stiff fingertips push the ball softly over the block; on sand the knuckles or a closed hand are required, so this pose keeps the fingers together and rigid.", "Am höchsten Punkt des Sprungs schieben die steifen Fingerspitzen den Ball weich über den Block; im Sand sind Knöchel oder geschlossene Hand verlangt, darum bleiben die Finger in dieser Pose geschlossen und steif.", [-2, -4], 8, { to: [0.22, 0.6, 0.02], elbow: [0.18, 0.3, -0.06], palm: [0.7, 0.6, 0], fingers: [-0.5, 0.85, 0] }, [-10, -10, -10]),
  shot("cut-contact", "Cut shot, ball contact", "Cut-Shot, Ballkontakt", "The hand meets the ball on its outside with the wrist turned in and sends it sharply cross-court along the net.", "Die Hand trifft den Ball an der Aussenseite mit eingedrehtem Handgelenk und schickt ihn scharf diagonal am Netz entlang.", [-4, 4], 26, { to: [0.26, 0.56, 0.14], palm: [0.35, -0.25, 0.9], fingers: [0.2, 0.95, -0.2] }, OPEN),
  shot("roll-contact", "Roll shot, ball contact", "Roll-Shot, Ballkontakt", "The open hand comes under and behind the ball with the wrist laid back and rolls over it for a high, short arc.", "Die offene Hand kommt mit zurückgelegtem Handgelenk unter und hinter den Ball und rollt über ihn für einen hohen, kurzen Bogen.", [-2, -4], 10, { to: [0.14, 0.6, 0.02], elbow: [0.14, 0.3, -0.08], palm: [0.55, 0.83, 0], fingers: [-0.83, 0.55, 0] }, OPEN),
  shot("pokey-contact", "Pokey, ball contact", "Pokey, Ballkontakt", "The knuckles of the bent fingers poke the ball over the block with a stiff wrist.", "Die Knöchel der gebeugten Finger stossen den Ball mit steifem Handgelenk über den Block.", [-2, -4], 8, { to: [0.2, 0.6, 0.02], elbow: [0.16, 0.3, -0.06], palm: [1, 0, 0], fingers: [0, 1, 0] }, KNUCKLES),
  key("soft-follow", "Shot follow-through", "Ausklang nach dem Shot", "Falling after a shot: the hitting arm stays high and relaxed.", "Im Fallen nach einem Shot: der Schlagarm bleibt hoch und locker.",
    { hip: 1.405, shift: 1.9, pelvis: [-8, 2], trunk: [-6, -6, 8, 4], turn: [12], feet: flightLegs([22, -30, -25], [20, -36, -25]), hands: { l: { to: [0.05, -0.4, 0.05], elbow: [-0.15, -0.25, -0.1] }, r: { to: [0.34, 0.36, 0.06], elbow: [0.24, 0.06, -0.08] } }, met: 10, breathing: "play" }),
];
//#endregion

//#region 🧱️Block
const blockFeet = pair(0.1, 0.2, 8);
const blockToes = (heel: number) => feet(onToes("l", 0.1, 0.2, 8, heel), onToes("r", 0.1, -0.2, 8, heel));
const block: Design[] = [
  named("block-ready", "Block, ready at the net", "Block, bereit am Netz", "Close to the net, upright with slightly bent knees, the open hands in front of the shoulders.", "Nah am Netz, aufrecht mit leicht gebeugten Knien, die offenen Hände vor den Schultern.",
    { hip: 0.93, pelvis: [-8], trunk: [-3, -2, 8, 6], feet: blockFeet, hands: both({ to: [0.24, 0.16, 0.02], elbow: [0.2, -0.2, -0.08], palm: [1, 0, 0], fingers: [0, 1, 0] }), grip: { l: OPEN, r: OPEN }, met: 4, breathing: "play" }),
  key("block-load", "Block, loading", "Block, Ausholen", "Quick, deep knee bend into the sand, the hands stay high.", "Schnelle, tiefe Kniebeuge in den Sand, die Hände bleiben oben.",
    { hip: 0.78, pelvis: [-24], trunk: [-6, -4, 14, 10], feet: blockFeet, hands: both({ to: [0.26, 0.04, 0.02], elbow: [0.16, -0.26, -0.1], palm: [1, 0, 0], fingers: [0, 1, 0] }), grip: { l: OPEN, r: OPEN }, met: 9, breathing: "play" }),
  key("block-takeoff", "Block, take-off", "Block, Absprung", "The legs extend onto the toes, the arms shoot up along the net.", "Die Beine strecken sich bis auf die Zehen, die Arme schiessen am Netz entlang nach oben.",
    { hip: 1.03, shift: 0.1, pelvis: [-2], trunk: [0, 2, 8, 6], feet: blockToes(46), hands: both({ to: [0.2, 0.5, 0.03], elbow: [0.22, 0.14, -0.06], palm: [1, 0, 0], fingers: [0, 1, 0] }), grip: { l: OPEN, r: OPEN }, met: 10, breathing: "play" }),
  key("block-reach", "Block, arms extended", "Block, Arme gestreckt", "In the air with both arms extended straight up beside the ears.", "In der Luft mit beiden Armen gestreckt neben den Ohren.",
    { hip: 1.33, shift: 0.1, pelvis: [-3], trunk: [0, 0, 4, 0], feet: flightLegs([8, -12, -35], [8, -12, -35]), hands: both({ to: [0.14, 0.64, 0.05], palm: [1, 0.1, 0], fingers: [0.1, 1, 0] }), grip: { l: OPEN, r: OPEN }, met: 10, breathing: "play" }),
  named("block-penetrate", "Block, hands over the net", "Block, Hände über dem Netz", "At the top of a 0.40 m jump from sand: the arms reach over the net with spread fingers and the palms angled down into the court, the body piked.", "Am höchsten Punkt eines 0,40-m-Sprungs aus dem Sand: die Arme greifen mit gespreizten Fingern über das Netz, die Handflächen zeigen schräg ins Feld, der Körper ist leicht geklappt.",
    { hip: 1.43, shift: 0.1, pelvis: [-2], trunk: [-6, -6, 2, 0], feet: flightLegs([18, -8, -35], [18, -8, -35]), hands: both({ to: [0.32, 0.59, 0.06], palm: [0.85, -0.5, 0], fingers: [0.5, 0.85, 0] }), grip: { l: OPEN, r: OPEN }, met: 10, breathing: "play" }),
  key("block-landing", "Block, landing", "Block, Landung", "Both balls of the feet touch the sand, the hands come down in front.", "Beide Fussballen berühren den Sand, die Hände kommen vorn herunter.",
    { hip: 1, shift: 0.1, pelvis: [-6], trunk: [-2, -2, 8, 6], feet: blockToes(44), hands: both({ to: [0.22, 0.3, 0.02], elbow: [0.2, -0.08, -0.1], palm: [1, 0, 0] }), grip: { l: OPEN, r: OPEN }, met: 9, breathing: "play" }),
];
//#endregion

//#region 🎯️Serves
const serveFeet = feet({ flat: [0.2, 0.1, -10] }, { flat: [-0.16, -0.16, 40] });
const backToes = (heel: number): Foot => onToes("r", -0.16, -0.16, 40, heel);
const holdLeft: Hand = { to: [0.4, -0.22, 0.1], elbow: [0.14, -0.3, -0.04], palm: [0, 1, 0] };
const serves: Design[] = [
  named("serve-stance", "Serve stance", "Aufschlagstellung", "Behind the end line, left foot ahead, hips turned to the hitting side, the ball on the left hand in front of the chest.", "Hinter der Grundlinie, linker Fuss vorn, Hüfte zur Schlagseite gedreht, der Ball auf der linken Hand vor der Brust.",
    { hip: 0.95, pelvis: [-4, -28], trunk: [-2, 0, 4, 2], turn: [0, 28], feet: serveFeet, hands: { l: holdLeft, r: { to: [0.2, -0.04, 0.12], elbow: [0, -0.26, -0.12], palm: [0.8, -0.2, 0.5] } }, grip: { l: CUPPED }, met: 3, breathing: "play" }),
  key("float-toss", "Float serve, toss", "Flatteraufschlag, Anwurf", "A low toss without spin leaves the left hand at head height, the hitting hand is drawn back beside the ear.", "Ein niedriger Anwurf ohne Drall verlässt die linke Hand auf Kopfhöhe, die Schlaghand ist neben dem Ohr zurückgezogen.",
    { hip: 0.93, pelvis: [-2, -32], trunk: [0, 2, 6, 4], turn: [-18, 34], feet: serveFeet, hands: { l: { to: [0.42, 0.22, 0.06], palm: [0, 1, 0] }, r: { to: [-0.04, 0.24, 0.06], elbow: [-0.22, 0.06, -0.16], palm: [0.9, 0.1, 0.3] } }, grip: { l: OPEN, r: OPEN }, met: 5, breathing: "play" }),
  named("float-contact", "Float serve, ball contact", "Flatteraufschlag, Ballkontakt", "The weight moves onto the front foot and the firm, flat palm punches the centre of the ball high in front of the hitting shoulder.", "Das Gewicht geht auf den vorderen Fuss und die feste, flache Handfläche schlägt die Ballmitte hoch vor der Schlagschulter.",
    { hip: 0.975, shift: 0.1, pelvis: [-4, -6], trunk: [-2, -2, 6, 4], turn: [10, 4], feet: feet({ flat: [0.2, 0.1, -10] }, backToes(35)), hands: { l: { to: [0.12, -0.36, 0.1], elbow: [-0.08, -0.28, -0.08] }, r: { to: [0.26, 0.6, 0.03], palm: [1, 0, 0], fingers: [0, 1, 0] } }, grip: { r: OPEN }, met: 6, breathing: "play" }),
  key("float-follow", "Float serve, short follow-through", "Flatteraufschlag, kurzer Ausklang", "The hand stops right after the hit so the ball leaves without spin.", "Die Hand stoppt gleich nach dem Treffpunkt, damit der Ball ohne Drall abfliegt.",
    { hip: 0.97, shift: 0.14, pelvis: [-6, -2], trunk: [-4, -3, 6, 4], turn: [12, 2], feet: feet({ flat: [0.2, 0.1, -10] }, backToes(40)), hands: { l: { to: [0.1, -0.4, 0.08], elbow: [-0.08, -0.28, -0.08] }, r: { to: [0.44, 0.46, 0.04], palm: [1, -0.1, 0], fingers: [0.1, 1, 0] } }, grip: { r: OPEN }, met: 6, breathing: "play" }),
  key("topspin-toss", "Topspin serve, toss", "Topspin-Aufschlag, Anwurf", "A high toss; the left arm points at the ball, the hitting elbow is cocked deep and the back arches.", "Ein hoher Anwurf; der linke Arm zeigt zum Ball, der Schlagellbogen ist tief gespannt und der Rücken gestreckt.",
    { hip: 0.88, pelvis: [4, -36], trunk: [6, 10, 8, 6], turn: [-30, 40], feet: serveFeet, hands: { l: { to: [0.22, 0.6, 0.04], palm: [0.4, 0, 0.9] }, r: { to: [-0.1, 0.24, 0.08], elbow: [-0.26, 0.08, -0.16], palm: [0.5, 0.5, 0.7] } }, grip: { l: OPEN, r: OPEN }, met: 6, breathing: "play" }),
  named("topspin-contact", "Topspin serve, ball contact", "Topspin-Aufschlag, Ballkontakt", "Up on the toes at full reach: the palm meets the ball from behind and above and the wrist snaps over it.", "Auf den Zehen in voller Streckung: die Handfläche trifft den Ball von hinten oben und das Handgelenk klappt über ihn.",
    { hip: 1.03, shift: 0.12, pelvis: [-4, -4], trunk: [-4, -6, 6, 2], turn: [14], feet: feet(onToes("l", 0.2, 0.1, -10, 40), backToes(55)), hands: { l: { to: [0.14, -0.26, 0.14], elbow: [-0.06, -0.26, -0.08] }, r: { to: [0.16, 0.64, 0.03], palm: [0.85, -0.5, 0], fingers: [0.5, 0.85, 0] } }, grip: { r: OPEN }, met: 7, breathing: "play" }),
  key("topspin-follow", "Topspin serve, follow-through", "Topspin-Aufschlag, Durchschwung", "The hitting arm swings down across the body and the right foot steps into the court.", "Der Schlagarm schwingt vor dem Körper nach unten und der rechte Fuss tritt ins Feld.",
    { hip: 0.93, shift: 0.3, pelvis: [-16, 10], trunk: [-14, -10, 12, 8], turn: [30, -10], feet: feet({ flat: [0.2, 0.1, -10] }, { ball: [0.58, -0.14, 20, 5] }), hands: { l: { to: [0, -0.44, 0.02], elbow: [-0.14, -0.26, -0.08] }, r: { to: [0.3, -0.34, 0.28], palm: [0, -0.8, 0.5] } }, met: 7, breathing: "play" }),
  key("jump-serve-stance", "Jump serve, start", "Sprungaufschlag, Ausgangsstellung", "Three steps behind the end line, the ball low in front on the hitting hand.", "Drei Schritte hinter der Grundlinie, der Ball tief vorn auf der Schlaghand.",
    { hip: 0.96, pelvis: [-4], trunk: [-2, 0, 4, 2], feet: feet({ flat: [0.04, 0.12, 6] }, { flat: [0, -0.12, 6] }), hands: { l: { to: [0.3, -0.46, 0.12], palm: [0, 0.6, 0.8] }, r: { to: [0.34, -0.44, 0.08], palm: [0.2, 1, 0] } }, grip: { r: CUPPED }, met: 3, breathing: "play" }),
  key("jump-serve-toss", "Jump serve, toss on the first step", "Sprungaufschlag, Anwurf im ersten Schritt", "With the first step the hitting hand throws the ball high and ahead with topspin.", "Mit dem ersten Schritt wirft die Schlaghand den Ball mit Vorwärtsdrall hoch nach vorn.",
    { hip: 0.9, shift: 0.35, pelvis: [-8], trunk: [0, 4, 10, 8], feet: feet({ flat: [0.6, 0.1, 4] }, { ball: [-0.12, -0.12, 45, 4] }), hands: { l: { to: [0.1, -0.56, 0], palm: [0, 0, 1] }, r: { to: [0.34, 0.44, 0.04], palm: [0.3, 0.9, 0] } }, grip: { r: OPEN }, met: 7, breathing: "play" }),
  key("jump-float-carry", "Jump float serve, first step", "Sprungflatteraufschlag, erster Schritt", "The first step with the ball carried in both hands in front of the chest.", "Der erste Schritt mit dem Ball in beiden Händen vor der Brust.",
    { hip: 0.9, shift: 0.35, pelvis: [-10], trunk: [-4, -2, 8, 6], feet: feet({ flat: [0.6, 0.1, 4] }, { ball: [-0.12, -0.12, 45, 4] }), hands: { l: { to: [0.36, -0.26, 0.13], palm: [0, 0.8, 0.6] }, r: { to: [0.36, -0.26, 0.13], palm: [0, 0.8, 0.6] } }, grip: { l: CUPPED, r: CUPPED }, met: 6, breathing: "play" }),
  key("jump-float-toss", "Jump float serve, toss in the plant", "Sprungflatteraufschlag, Anwurf im Stemmschritt", "A short step-close; the left hand lifts the ball just above head height while the hitting hand draws back.", "Ein kurzer Stemmschritt; die linke Hand hebt den Ball knapp über Kopfhöhe, während die Schlaghand zurückgeht.",
    { hip: 0.8, shift: 0.9, pelvis: [-20, -12], trunk: [-6, -2, 12, 8], turn: [-6, 10], feet: feet({ flat: [1.24, 0.15, -20] }, { flat: [0.98, -0.14, 20] }), hands: { l: { to: [0.4, 0.24, 0.06], palm: [0, 1, 0] }, r: { to: [-0.06, 0.18, 0.02], elbow: [-0.2, 0, -0.16], palm: [0.9, 0.1, 0.3] } }, grip: { l: OPEN, r: OPEN }, met: 8, breathing: "play" }),
  key("jump-float-takeoff", "Jump float serve, take-off", "Sprungflatteraufschlag, Absprung", "A low, controlled take-off with the hitting hand already high.", "Ein niedriger, kontrollierter Absprung mit schon hoher Schlaghand.",
    { hip: 1.03, shift: 1.18, pelvis: [-2, -12], trunk: [2, 2, 8, 6], turn: [-12, 12], feet: feet(onToes("l", 1.24, 0.15, -20, 46), onToes("r", 0.98, -0.14, 20, 46)), hands: { l: { to: [0.3, 0.4, 0.05], elbow: [0.24, 0.06, -0.06] }, r: { to: [-0.08, 0.3, 0.02], elbow: [-0.22, 0.1, -0.16], palm: [0.9, 0.1, 0.3] } }, grip: { r: OPEN }, met: 9, breathing: "play" }),
  key("jump-float-contact", "Jump float serve, ball contact", "Sprungflatteraufschlag, Ballkontakt", "At the top of a 0.28 m jump the firm palm punches the ball without wrist snap.", "Am höchsten Punkt eines 0,28-m-Sprungs schlägt die feste Handfläche den Ball ohne Handgelenkeinsatz.",
    { hip: 1.31, shift: 1.26, pelvis: [-2, -4], trunk: [-2, -2, 6, 4], turn: [8], feet: flightLegs([10, -35, -30], [4, -45, -30]), hands: { l: { to: [0.14, -0.3, 0.12], elbow: [-0.06, -0.26, -0.08] }, r: { to: [0.26, 0.6, 0.03], palm: [1, 0, 0], fingers: [0, 1, 0] } }, grip: { r: OPEN }, met: 9, breathing: "play" }),
];
const skyFeet = feet({ flat: [0.22, 0.03, -60] }, { flat: [-0.22, -0.03, 60] });
const sky: Design[] = [
  key("skyball-stance", "Sky ball, stance", "Skyball, Ausgangsstellung", "Side-on to the net with the left shoulder ahead, knees bent, the ball on the left hand at waist height.", "Seitlich zum Netz mit der linken Schulter vorn, Knie gebeugt, der Ball auf der linken Hand in Hüfthöhe.",
    { hip: 0.88, pelvis: [-12, -62], trunk: [-6, -2, 8, 4], turn: [0, 45], feet: skyFeet, hands: { l: { at: [0.08, 1.02, -0.4], palm: [0, 1, 0] }, r: { at: [-0.22, 0.78, -0.14] } }, grip: { l: CUPPED, r: FIST }, met: 3, breathing: "play" }),
  key("skyball-backswing", "Sky ball, backswing", "Skyball, Ausholen", "The knees sink deep and the hitting arm swings straight back and down.", "Die Knie gehen tief und der Schlagarm schwingt gestreckt nach hinten unten.",
    { hip: 0.78, shift: -0.05, side: 0.09, pelvis: [-24, -66], trunk: [-8, -4, 14, 8], turn: [0, 45], feet: skyFeet, hands: { l: { at: [0.08, 0.96, -0.36], palm: [0, 1, 0] }, r: { to: [-0.2, -0.42, 0.38] } }, grip: { l: CUPPED, r: FIST }, met: 6, breathing: "play" }),
  named("skyball-contact", "Sky ball, ball contact", "Skyball, Ballkontakt", "The legs drive up and the heel of the fist hits the ball from below at waist height, straight up into the sun.", "Die Beine drücken hoch und der Handballen der Faust trifft den Ball von unten in Hüfthöhe, steil hinauf in die Sonne.",
    { hip: 0.9, pelvis: [-6, -58], trunk: [0, 2, 10, 8], turn: [8, 40], feet: feet({ flat: [0.22, 0.03, -60] }, onToes("r", -0.22, -0.03, 60, 30)), hands: { l: { at: [0.3, 1.1, -0.2] }, r: { at: [0.04, 1.04, -0.38], palm: [0, 1, 0] } }, grip: { r: FIST }, met: 8, breathing: "play" }),
  key("skyball-follow", "Sky ball, follow-through", "Skyball, Durchschwung", "The hitting arm follows the ball up above the head, the body is fully extended on the toes and the eyes follow the ball.", "Der Schlagarm folgt dem Ball über den Kopf, der Körper ist auf den Zehen ganz gestreckt und der Blick folgt dem Ball.",
    { hip: 1, pelvis: [4, -50], trunk: [4, 6, 14, 16], turn: [10, 30], feet: feet(onToes("l", 0.22, 0.03, -60, 35), onToes("r", -0.22, -0.03, 60, 45)), hands: { l: { at: [0.36, 1.25, 0] }, r: { at: [-0.08, 2.14, -0.22] } }, grip: { r: FIST }, met: 8, breathing: "play" }),
];
//#endregion

//#region 🤲️Setting, passing, defence
const setFeet = feet({ flat: [0.02, 0.2, 8] }, { flat: [0.14, -0.2, 8] });
const ball: Design[] = [
  key("set-ready", "Hand set, hands up", "Oberes Zuspiel, Hände oben", "Under the ball with the right foot slightly ahead, the hands form a ball-shaped window above the forehead.", "Unter dem Ball mit dem rechten Fuss leicht vorn, die Hände formen über der Stirn ein ballförmiges Fenster.",
    { hip: 0.88, pelvis: [-10], trunk: [-2, 2, 14, 12], feet: setFeet, hands: both({ to: [0.2, 0.4, 0.09], elbow: [0.26, 0.06, -0.16], palm: [0.3, 0.55, 0.75], fingers: [-0.5, 0.75, -0.3] }), grip: { l: OPEN, r: OPEN }, met: 6, breathing: "play" }),
  named("set-contact", "Hand set, ball contact", "Oberes Zuspiel, Ballkontakt", "The ball sinks into all ten finger pads above the forehead, elbows and knees bent; on sand the contact is long and clean.", "Der Ball sinkt über der Stirn in alle zehn Fingerkuppen, Ellbogen und Knie gebeugt; im Sand ist der Kontakt lang und sauber.",
    { hip: 0.84, pelvis: [-12], trunk: [-2, 2, 16, 14], feet: setFeet, hands: both({ to: [0.17, 0.37, 0.095], elbow: [0.25, 0.02, -0.18], palm: [0.3, 0.55, 0.75], fingers: [-0.5, 0.75, -0.3] }), grip: { l: [-10, -10, -10], r: [-10, -10, -10] }, met: 7, breathing: "play" }),
  key("set-release", "Hand set, release", "Oberes Zuspiel, Abspiel", "Legs and arms extend together and the ball leaves the fingers without spin.", "Beine und Arme strecken sich gemeinsam und der Ball verlässt die Finger ohne Drall.",
    { hip: 0.96, pelvis: [-4], trunk: [0, 2, 10, 8], feet: feet(onToes("l", 0.02, 0.2, 8, 28), onToes("r", 0.14, -0.2, 8, 28)), hands: both({ to: [0.26, 0.58, 0.06], palm: [0.7, 0.6, 0.2], fingers: [-0.4, 0.8, 0] }), grip: { l: OPEN, r: OPEN }, met: 7, breathing: "play" }),
  key("platform-low", "Platform low", "Spielbrett tief", "Deep in the knees with the forearm platform formed low in front.", "Tief in den Knien mit dem Unterarm-Spielbrett tief vor dem Körper.",
    { hip: 0.7, pelvis: [-34], trunk: [-8, -4, 18, 12], feet: pair(0.14, 0.38, 16), hands: platform(0.5, -0.36, [0.8, -0.6, 0]), grip: { l: CUPPED, r: CUPPED }, met: 6, breathing: "play" }),
  named("pass-contact", "Forearm pass, ball contact", "Annahme im Bagger, Ballkontakt", "The ball meets the quiet forearm platform above the wrists in front of the body; the legs, not the arms, give the direction.", "Der Ball trifft das ruhige Unterarm-Spielbrett oberhalb der Handgelenke vor dem Körper; die Beine, nicht die Arme, geben die Richtung.",
    { hip: 0.76, pelvis: [-30], trunk: [-8, -4, 16, 10], feet: pair(0.14, 0.38, 16), hands: platform(0.52, -0.26, [0.9, -0.45, 0]), grip: { l: CUPPED, r: CUPPED }, met: 7, breathing: "play" }),
  key("pass-follow", "Forearm pass, follow", "Annahme im Bagger, Nachgehen", "The legs lift the platform a little towards the target.", "Die Beine heben das Spielbrett ein wenig zum Ziel.",
    { hip: 0.84, pelvis: [-24], trunk: [-6, -4, 14, 10], feet: pair(0.14, 0.38, 16), hands: platform(0.55, -0.14, [0.95, -0.25, 0]), grip: { l: CUPPED, r: CUPPED }, met: 7, breathing: "play" }),
  key("bump-set-contact", "Bump set, ball contact", "Baggerzuspiel, Ballkontakt", "Facing the target, the nearly level platform meets the ball at waist height.", "Zum Ziel gerichtet trifft das fast waagrechte Spielbrett den Ball in Hüfthöhe.",
    { hip: 0.84, pelvis: [-18], trunk: [-4, 0, 14, 12], feet: pair(0.14, 0.38, 16), hands: platform(0.5, -0.2, [0.95, -0.3, 0]), grip: { l: CUPPED, r: CUPPED }, met: 7, breathing: "play" }),
  key("bump-set-follow", "Bump set, lift", "Baggerzuspiel, Heben", "The legs extend and the platform lifts to shoulder height, sending the ball high along the net.", "Die Beine strecken sich und das Spielbrett hebt bis Schulterhöhe, der Ball steigt hoch am Netz entlang.",
    { hip: 0.93, pelvis: [-8], trunk: [0, 2, 12, 10], feet: pair(0.14, 0.38, 16), hands: platform(0.54, 0.04, [1, 0.05, 0]), grip: { l: CUPPED, r: CUPPED }, met: 7, breathing: "play" }),
];
const digHands = (x: number, y: number, z: number): { l: Hand; r: Hand } => ({ l: { at: [x, y, z + 0.018], palm: [0, 0.45, -0.9], fingers: [0.8, -0.5, 0.3] }, r: { at: [x, y, z - 0.018], palm: [0, 0.45, 0.9], fingers: [0.8, -0.5, 0.3] } });
const digLeft: Foot = { flat: [0.14, 0.79, 38] };
const defence: Design[] = [
  key("dig-lunge", "Dig, lunge to the left", "Abwehr, Ausfallschritt nach links", "A long step to the left into the sand, the platform already low beside the knee.", "Ein langer Schritt nach links in den Sand, das Spielbrett schon tief neben dem Knie.",
    { hip: 0.62, side: 0.22, pelvis: [-30, 12, 14], trunk: [-8, -4, 16, 10], turn: [10, 0, 8], feet: feet(digLeft, { ball: [0.183, -0.384, 25, 16] }), hands: digHands(0.5, 0.5, 0.6), grip: { l: CUPPED, r: CUPPED }, met: 9, breathing: "play" }),
  named("dig-contact", "Dig, ball contact", "Abwehr, Ballkontakt", "Low over the left knee the platform gets under the hard-driven ball beside the body and turns it up into the court.", "Tief über dem linken Knie kommt das Spielbrett neben dem Körper unter den hart geschlagenen Ball und lenkt ihn hoch ins Feld.",
    { hip: 0.52, side: 0.3, pelvis: [-34, 14, 18], trunk: [-8, -4, 18, 12], turn: [10, 0, 8], feet: feet(digLeft, { ball: [0.183, -0.384, 40, 16] }), hands: digHands(0.52, 0.42, 0.68), grip: { l: CUPPED, r: CUPPED }, met: 9, breathing: "play" }),
  key("dig-recover", "Dig, recover", "Abwehr, Aufrichten", "The left leg pushes the body back towards the middle.", "Das linke Bein drückt den Körper zurück zur Mitte.",
    { hip: 0.7, side: 0.16, pelvis: [-28, 6, 8], trunk: [-8, -4, 16, 10], feet: feet(digLeft, { flat: [0.1, -0.36, 16] }), hands: both(guard), met: 8, breathing: "play" }),
  key("sprawl-lunge", "Sprawl, lunge ahead", "Hechtbagger, Ausfallschritt nach vorn", "A long step ahead with the trunk low and the platform reaching for the short ball.", "Ein langer Schritt nach vorn mit tiefem Rumpf, das Spielbrett greift nach dem kurzen Ball.",
    { hip: 0.62, shift: 0.35, pelvis: [-36], trunk: [-18, -10, 24, 16], feet: feet({ flat: [0.85, 0.14, 0] }, { ball: [0.183, -0.36, 40, 10] }), hands: platform(0.5, -0.38, [0.9, -0.4, 0]), grip: { l: CUPPED, r: CUPPED }, met: 9, breathing: "play" }),
  key("sprawl-contact", "Sprawl, ball contact", "Hechtbagger, Ballkontakt", "The chest drops over the front knee and the platform lifts the ball a hand above the sand.", "Die Brust fällt über das vordere Knie und das Spielbrett hebt den Ball eine Handbreit über dem Sand.",
    { hip: 0.42, shift: 0.75, pelvis: [-30], trunk: [-36, -24, 30, 22], feet: feet({ ball: [0.886, 0.14, 35, 0] }, { air: [-20, -40, -45] }), hands: platform(0.52, -0.34, [0.95, -0.3, 0]), grip: { l: CUPPED, r: CUPPED }, met: 9, breathing: "play" }),
  named("sprawl-down", "Prone on the sand", "Bauchlage im Sand", "After the sprawl or the dive: chest and thighs lie on the sand, the arms are stretched ahead, the head is up.", "Nach Hechtbagger oder Sandhecht: Brust und Oberschenkel liegen im Sand, die Arme sind nach vorn gestreckt, der Kopf ist oben.",
    { hip: 0.16, shift: 1.25, pelvis: [-90], trunk: [4, 6, 24, 20], feet: flightLegs([8, -14, -50], [8, -14, -50]), hands: { l: { at: [2.2, 0.05, 0.2], palm: [0, -1, 0] }, r: { at: [2.2, 0.05, -0.2], palm: [0, -1, 0] } }, settle: ["sternum", "knee-l", "knee-r"], touch: ["sternum", "knee-l", "knee-r", "palm-l", "palm-r"], met: 6, breathing: "play" }),
  key("sprawl-kneel", "Up on hands and knees", "Auf Händen und Knien", "The hands push the trunk off the sand, the knees are under the hips.", "Die Hände drücken den Rumpf vom Sand, die Knie sind unter der Hüfte.",
    { hip: 0.5, shift: 1.2, pelvis: [-80], trunk: [0, 0, 20, 14], feet: flightLegs([80, -75, -50], [80, -75, -50]), hands: { l: { at: [1.7, 0.04, 0.19], palm: [0, -1, 0] }, r: { at: [1.7, 0.04, -0.19], palm: [0, -1, 0] } }, settle: ["knee-l", "knee-r"], touch: ["knee-l", "knee-r", "palm-l", "palm-r"], met: 6, breathing: "play" }),
  key("dive-drive", "Sand dive, drive", "Sandhecht, Antritt", "A hard step ahead with the trunk already falling forward.", "Ein harter Schritt nach vorn, der Rumpf fällt schon nach vorn.",
    { hip: 0.64, shift: 0.35, pelvis: [-46], trunk: [-8, -4, 22, 16], feet: feet({ flat: [0.8, 0.12, 0] }, { ball: [0.183, -0.3, 45, 10] }), hands: { l: { to: [0.4, -0.3, 0.04] }, r: { to: [0.55, -0.1, 0.06], palm: [0, 0.45, 0.9] } }, grip: { r: FIST }, met: 10, breathing: "play" }),
  key("dive-push", "Sand dive, push-off", "Sandhecht, Abdruck", "The left leg pushes the body flat over the sand, the hitting arm reaches ahead.", "Das linke Bein drückt den Körper flach über den Sand, der Spielarm greift nach vorn.",
    { hip: 0.58, shift: 0.95, pelvis: [-72], trunk: [-2, 0, 26, 18], feet: feet({ ball: [0.886, 0.12, 65, 0] }, { air: [-10, -30, -40] }), hands: { l: { to: [0.48, -0.28, 0.04] }, r: { to: [0.62, -0.02, 0.08], palm: [0, 0.45, 0.9] } }, grip: { r: FIST }, met: 10, breathing: "play" }),
  named("dive-flight", "Sand dive, ball contact in flight", "Sandhecht, Ballkontakt im Flug", "Flying flat above the sand at full stretch: the extended right forearm gets under the ball a hand above the sand, the left hand is ready to brace.", "Flach über dem Sand in voller Streckung: der gestreckte rechte Unterarm kommt eine Handbreit über dem Sand unter den Ball, die linke Hand ist zum Abstützen bereit.",
    { hip: 0.36, shift: 1.38, pelvis: [-88], trunk: [6, 8, 26, 20], feet: flightLegs([-12, -12, -45], [-14, -20, -45]), hands: { l: { to: [0.44, -0.2, 0.02], palm: [0, -1, 0] }, r: { to: [0.64, -0.1, 0.08], palm: [0, 0.45, 0.9] } }, grip: { r: FIST }, met: 10, breathing: "play" }),
  key("dive-landing", "Sand dive, landing", "Sandhecht, Landung", "The chest lands first with the back arched and the legs up; the left hand brakes in the sand.", "Die Brust landet zuerst mit gespanntem Rücken und angehobenen Beinen; die linke Hand bremst im Sand.",
    { hip: 0.2, shift: 1.65, pelvis: [-96], trunk: [6, 8, 26, 20], feet: flightLegs([-20, -35, -45], [-22, -40, -45]), hands: { l: { at: [2.44, 0.05, 0.22], palm: [0, -1, 0] }, r: { at: [2.74, 0.07, -0.2], palm: [0, -1, 0] } }, settle: ["sternum"], touch: ["sternum", "palm-l"], met: 10, breathing: "play" }),
];
//#endregion

//#region 🤘️Signals and celebration
const signal = (id: string, en: string, de: string, den: string, dde: string, grip: Grip): Design => named(id, en, de, den, dde,
  { hip: 0.93, pelvis: [-14], trunk: [-6, -2, 10, 6], feet: pair(0.06, 0.24, 10), hands: both({ to: [-0.25, -0.52, 0.1], elbow: [-0.16, -0.27, -0.06], palm: [-1, 0, 0], fingers: [0, -1, 0] }), grip: { l: grip, r: grip }, met: 2.5, breathing: "play" });
const signals: Design[] = [
  signal("signal-line", "Block signal: line", "Blockzeichen: Linie", "Both hands behind the back show one finger: the blocker takes the line; each hand speaks for the attacker on its side.", "Beide Hände hinter dem Rücken zeigen einen Finger: der Block nimmt die Linie; jede Hand gilt für den Angreifer auf ihrer Seite.", ONE),
  signal("signal-angle", "Block signal: angle", "Blockzeichen: Diagonale", "Both hands behind the back show two fingers: the blocker takes the angle (cross-court).", "Beide Hände hinter dem Rücken zeigen zwei Finger: der Block nimmt die Diagonale.", TWO),
  signal("signal-no-block", "Block signal: no block", "Blockzeichen: kein Block", "Both hands behind the back are fists: the blocker pulls off the net and defends.", "Beide Hände hinter dem Rücken sind Fäuste: der Block löst sich vom Netz und verteidigt.", FIST),
  signal("signal-ball", "Block signal: ball", "Blockzeichen: Ball", "Both hands behind the back are open: the blocker reads and blocks the ball.", "Beide Hände hinter dem Rücken sind offen: der Block liest und blockt auf den Ball.", OPEN),
];
const celebrate: Design[] = [
  key("celebrate-crouch", "Celebration, wind-up", "Jubel, Ausholen", "Knees bent and both fists low before the fist pump.", "Knie gebeugt und beide Fäuste tief vor der Jubelfaust.",
    { hip: 0.78, pelvis: [-26], trunk: [-10, -8, 10, 6], feet: pair(0.12, 0.26, 12), hands: both({ to: [0.22, -0.3, 0.08], elbow: [0, -0.28, -0.1] }), grip: { l: FIST, r: FIST }, met: 6, breathing: "play" }),
  key("celebrate-pump", "Celebration, fist pump", "Jubel, Faust", "The right fist punches up, the left fist is at the chest.", "Die rechte Faust stösst nach oben, die linke Faust ist an der Brust.",
    { hip: 0.955, shift: 0.1, pelvis: [2], trunk: [4, 6, 6, 10], feet: pair(0.12, 0.26, 12), hands: { l: { to: [0.24, -0.08, 0.12], elbow: [0.06, -0.28, -0.12] }, r: { to: [0.14, 0.52, 0.02], elbow: [0.2, 0.12, -0.12] } }, grip: { l: FIST, r: FIST }, met: 6, breathing: "play" }),
  named("celebrate-arms-up", "Celebration, arms up", "Jubel, Arme hoch", "Standing tall with both arms raised in a V and the hands open.", "Aufrecht mit beiden Armen zum V erhoben und offenen Händen.",
    { hip: 0.965, pelvis: [3], trunk: [3, 5, 8, 12], feet: pair(0.04, 0.2, 10), hands: both({ to: [0.04, 0.6, -0.2], palm: [1, 0, 0] }), grip: { l: OPEN, r: OPEN }, met: 4, breathing: "play" }),
];
//#endregion

//#region 🏃️Locomotion in sand
const toRight = (d: Design): Design => mirror(d, `${d.id.replace(/-l$/, "")}-r`, tx(`${d.title.en} (to the right)`, `${d.title.de} (nach rechts)`), tx(`Mirror image: ${d.description.en}`, `Spiegelbild: ${d.description.de}`));
const otherSide = (d: Design): Design => mirror(d, d.id.replace(/-l$/, "-r"), tx(d.title.en.replace("left", "right"), d.title.de.replace("link", "recht")), tx(`Mirror image: ${d.description.en}`, `Spiegelbild: ${d.description.de}`));
const swing = (ahead: boolean, reach: number): Hand => (ahead ? { to: [0.14 + reach, -0.24 + reach * 0.6, 0.08], elbow: [0.02, -0.3, -0.04] } : { to: [-0.06 - reach, -0.3 + reach * 0.3, 0.01], elbow: [-0.16 - reach * 0.4, -0.24, -0.05] });
const stride = (id: string, en: string, de: string, den: string, dde: string, hip: number, pitch: number, turn: number, l: Foot, r: Foot, reach: number, leftArmAhead: boolean, met: number): Design =>
  key(id, en, de, den, dde, { hip, pelvis: [pitch], trunk: [-4, -2, 6, 4], turn: [turn], feet: feet(l, r), hands: { l: swing(leftArmAhead, reach), r: swing(!leftArmAhead, reach) }, grip: { l: CUPPED, r: CUPPED }, met, breathing: "play" });
const jogL: Design[] = [
  stride("jog-contact-l", "Jog, left foot lands", "Trab, linker Fuss setzt auf", "The left foot lands flat a little ahead of the hips, the right leg trails with a bent knee, the arms swing against the legs.", "Der linke Fuss setzt flach etwas vor der Hüfte auf, das rechte Bein folgt mit gebeugtem Knie, die Arme schwingen gegengleich.", 0.9, -8, 8, { flat: [0.2, 0.08, 4] }, { air: [-10, -75, -20] }, 0.04, false, 8),
  stride("jog-push-l", "Jog, left foot pushes off", "Trab, linker Fuss drückt ab", "The left foot pushes off its ball behind the hips while the right knee drives ahead.", "Der linke Fuss drückt hinter der Hüfte vom Ballen ab, während das rechte Knie nach vorn zieht.", 0.93, -10, -8, { ball: [-0.28, 0.08, 40, 4] }, { air: [45, -80, 5] }, 0.04, true, 8),
];
const runL: Design[] = [
  stride("run-contact-l", "Run, left foot lands", "Lauf, linker Fuss setzt auf", "Sprinting in sand: the left forefoot lands under the leaning body, the right heel is high behind.", "Sprint im Sand: der linke Vorfuss setzt unter dem geneigten Körper auf, die rechte Ferse ist hoch hinten.", 0.88, -16, 12, { ball: [0.22, 0.07, 12, 2] }, { air: [-20, -105, -30] }, 0.12, false, 11),
  stride("run-push-l", "Run, left foot pushes off", "Lauf, linker Fuss drückt ab", "Sprinting in sand: the left leg extends far behind the hips, the right thigh drives up to the horizontal.", "Sprint im Sand: das linke Bein streckt sich weit hinter der Hüfte, der rechte Oberschenkel zieht bis in die Waagrechte.", 0.92, -18, -12, { ball: [-0.38, 0.07, 45, 2] }, { air: [72, -95, 5] }, 0.12, true, 11),
];
const backL: Design[] = [
  key("backpedal-reach-l", "Backpedal, left foot reaches back", "Rückwärtslauf, linker Fuss greift zurück", "Moving backwards with the eyes on the ball: the left foot reaches back onto its ball, the right foot is still flat ahead, the trunk stays over the feet.", "Rückwärts mit Blick zum Ball: der linke Fuss greift auf dem Ballen nach hinten, der rechte steht noch flach vorn, der Rumpf bleibt über den Füssen.",
    { hip: 0.86, pelvis: [-16], trunk: [-6, -4, 12, 10], feet: feet({ ball: [-0.3, 0.12, 30, 6] }, { flat: [0.22, -0.12, 6] }), hands: both(guard), met: 7, breathing: "play" }),
  key("backpedal-mid-l", "Backpedal, left stance", "Rückwärtslauf, linke Standphase", "The weight is on the flat left foot, the right foot swings back low over the sand.", "Das Gewicht liegt auf dem flachen linken Fuss, der rechte schwingt flach über dem Sand nach hinten.",
    { hip: 0.88, pelvis: [-16], trunk: [-6, -4, 12, 10], feet: feet({ flat: [-0.02, 0.12, 6] }, { air: [8, -42, 2] }), hands: both(guard), met: 7, breathing: "play" }),
];
const crossL: Design[] = [
  key("crossover-open-l", "Crossover to the left, open", "Kreuzschritt nach links, offen", "The left foot is planted wide towards the left, the hips are turned into the run and the eyes stay on the ball.", "Der linke Fuss steht weit nach links, die Hüfte ist in Laufrichtung gedreht und der Blick bleibt beim Ball.",
    { hip: 0.84, pelvis: [-18, 22], trunk: [-6, -4, 12, 8], turn: [-8, -22], feet: feet({ flat: [0.08, 0.4, 28] }, { ball: [0.286, -0.3, 30, 6] }), hands: { l: swing(false, 0.02), r: swing(true, 0.02) }, met: 9, breathing: "play" }),
  key("crossover-cross-l", "Crossover to the left, crossed", "Kreuzschritt nach links, gekreuzt", "The right foot has crossed in front of the left and lands flat, the left foot pushes off its ball behind it.", "Der rechte Fuss hat vor dem linken gekreuzt und setzt flach auf, der linke drückt dahinter vom Ballen ab.",
    { hip: 0.86, pelvis: [-18, 36], trunk: [-6, -4, 12, 8], turn: [-12, -32], feet: feet({ ball: [0.166, -0.06, 35, 20] }, { flat: [0.2, 0.24, -30] }), hands: { l: swing(true, 0.02), r: swing(false, 0.02) }, met: 9, breathing: "play" }),
];
const locomotion: Design[] = [...jogL, ...jogL.map(otherSide), ...runL, ...runL.map(otherSide), ...backL, ...backL.map(otherSide), ...crossL, ...crossL.map(otherSide), ...shuffles.map(toRight)];
const backSet: Design[] = [
  key("back-set-contact", "Back set, ball contact", "Zuspiel über Kopf nach hinten, Ballkontakt", "The ball sinks into the fingers right above the forehead; the hips move under the ball and the back begins to arch.", "Der Ball sinkt direkt über der Stirn in die Finger; die Hüfte schiebt unter den Ball und der Rücken beginnt sich zu spannen.",
    { hip: 0.85, shift: 0.04, pelvis: [-4], trunk: [2, 6, 18, 16], feet: setFeet, hands: both({ to: [0.1, 0.4, 0.095], elbow: [0.22, 0.06, -0.18], palm: [0.1, 0.6, 0.75], fingers: [-0.6, 0.7, -0.3] }), grip: { l: [-10, -10, -10], r: [-10, -10, -10] }, met: 7, breathing: "play" }),
  key("back-set-release", "Back set, release", "Zuspiel über Kopf nach hinten, Abspiel", "The arms extend up and back over the head, the back is arched, the hips are pushed ahead and the head follows the ball.", "Die Arme strecken sich nach oben hinten über den Kopf, der Rücken ist gespannt, die Hüfte nach vorn geschoben und der Kopf folgt dem Ball.",
    { hip: 0.96, shift: 0.1, pelvis: [8], trunk: [8, 10, 16, 16], feet: feet(onToes("l", 0.02, 0.2, 8, 28), onToes("r", 0.14, -0.2, 8, 28)), hands: both({ to: [-0.1, 0.61, 0.07], palm: [-0.6, 0.7, 0.2], fingers: [-0.7, 0.7, 0] }), grip: { l: OPEN, r: OPEN }, met: 7, breathing: "play" }),
];
//#endregion

export const designs: Design[] = [ready, standing, ...shuffles, ...walks, ...locomotion, ...backSet, ...approach, ...shots, ...block, ...serves, ...sky, ...ball, ...defence, ...signals, ...celebrate];
