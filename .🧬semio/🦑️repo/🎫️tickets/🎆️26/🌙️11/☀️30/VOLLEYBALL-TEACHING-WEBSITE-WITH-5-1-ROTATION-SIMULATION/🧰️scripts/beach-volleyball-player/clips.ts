/** 🎞️ The clip designs of the beach volleyball player: key poses on a timeline in seconds, contact spans, phases and events. Jumps are ballistic:
 * the hips follow the parabola of the jump height from take-off (hip at 1.03 m on the toes), so a flight lasts 2·√(2h/g). Jump heights on sand:
 * spike and shots 0.50 m, jump serve 0.42 m, block 0.40 m, jump float serve 0.28 m. Every ball contact is a `motion` event whose target is the
 * anchor that meets the ball.
 * @see ./designs.ts — the poses @see ./dsl.ts — the design language */
import { tx, type ClipDesign, type Key, type Span, type T2 } from "./dsl.ts";

const G = 9.80665, TAKEOFF_HIP = 1.03;
const r3 = (x: number) => Math.round(x * 1000) / 1000;
/** 🪂️ A jump of height `h` leaving the sand at `t0`: the flight time and the key time and hip height at a fraction of the flight. */
const jump = (t0: number, h: number) => { const T = 2 * Math.sqrt((2 * h) / G); return { land: r3(t0 + T), at: (tau: number) => r3(t0 + tau * T), hip: (tau: number) => r3(TAKEOFF_HIP + h * 4 * tau * (1 - tau)) }; };
const contact = (t: number, en: string, de: string, target: string) => ({ t, kind: "motion" as const, title: tx(`Ball contact: ${en}`, `Ballkontakt: ${de}`), target });
const motion = (t: number, en: string, de: string, target?: string) => ({ t, kind: "motion" as const, title: tx(en, de), ...(target ? { target } : {}) });
const phase = (id: string, from: number, to: number, en: string, de: string, ballistic = false) => ({ id, span: [from, to] as Span, title: tx(en, de), ...(ballistic ? { ballistic } : {}) });

//#region 🧍️Stance and movement
const readyStance: ClipDesign = {
  id: "ready-stance", title: tx("Ready stance", "Bereitschaftsstellung"), description: tx("The wide, low stance of the sand game held alive: the hips bob 25 mm on the balls of the feet every 1.2 s, ready to move in any direction.", "Die breite, tiefe Stellung des Sandspiels in Bewegung gehalten: die Hüfte federt alle 1,2 s um 25 mm auf den Fussballen, bereit für jede Richtung."),
  durationS: 1.2, loop: true, keys: [{ t: 0, pose: "ready" }, { t: 0.6, pose: "ready", dy: -0.025, bones: { head: { angleDeg: 8 } } }],
  contacts: [["l", [0, 1.2]], ["r", [0, 1.2]]], phases: [phase("bob", 0, 1.2, "One bob on the balls of the feet", "Ein Federn auf den Fussballen")], events: [], met: 4,
};
/** 🦀️ The lateral sand step in place; `suffix` picks the mirrored key poses for the way to the right. */
const shuffle = (side: "left" | "right", de: string, suffix: string, lead: string, trail: string): ClipDesign => ({
  id: `shuffle-${side}`, title: tx(`Shuffle step to the ${side}`, `Nachstellschritt nach ${de}`), description: tx(`The lateral sand step to the ${side}, in place. The lead foot reaches out and plants flat, the trail foot closes without crossing; the feet lift only just clear of the sand. The simulator moves the player sideways.`, `Der seitliche Sandschritt nach ${de}, am Ort. Der Führfuss greift aus und setzt flach auf, der Nachstellfuss schliesst ohne zu kreuzen; die Füsse heben nur knapp aus dem Sand. Der Simulator bewegt die Spielperson seitwärts.`),
  durationS: 0.4, loop: true, keys: [{ t: 0, pose: `shuffle-wide${suffix}` }, { t: 0.1, pose: `shuffle-close${suffix}` }, { t: 0.2, pose: `shuffle-narrow${suffix}` }, { t: 0.3, pose: `shuffle-reach${suffix}` }],
  contacts: [[lead, [0, 0.2]], [trail, [0.2, 0.4]]], phases: [phase("close", 0, 0.2, "Trail foot closes", "Nachstellfuss schliesst"), phase("reach", 0.2, 0.4, "Lead foot reaches", "Führfuss greift aus")],
  events: [motion(0, "Lead foot plants", "Führfuss setzt auf", `contact-${lead}`), motion(0.2, "Trail foot plants", "Nachstellfuss setzt auf", `contact-${trail}`)], met: 7,
});
/** 🏃️ A forward or backward gait in place: four key poses per cycle (left, left, right, right), with flights where no foot is down. */
const gait = (id: string, title: T2, description: T2, durationS: number, poses: [string, string, string, string], second: number, down: Span, met: number): ClipDesign => {
  const half = durationS / 2, r3s = (x: number) => Math.round(x * 1000) / 1000, flies = down[1] < half, wraps = down[1] > half;
  return {
    id, title, description, durationS, loop: true,
    keys: [{ t: 0, pose: poses[0] }, { t: second, pose: poses[1] }, { t: half, pose: poses[2] }, { t: r3s(half + second), pose: poses[3] }],
    contacts: wraps ? [["l", down], ["r", [r3s(half), durationS], [0, r3s(down[1] - half)]]] : [["l", down], ["r", [r3s(half + down[0]), r3s(half + down[1])]]],
    phases: flies ? [phase("left-stance", 0, down[1], "Left stance", "Linke Standphase"), phase("flight-1", down[1], half, "Flight", "Flug", true), phase("right-stance", half, r3s(half + down[1]), "Right stance", "Rechte Standphase"), phase("flight-2", r3s(half + down[1]), durationS, "Flight", "Flug", true)] : [phase("left-stance", 0, half, "Left stance", "Linke Standphase"), phase("right-stance", half, durationS, "Right stance", "Rechte Standphase")],
    events: [{ t: 0, kind: "contact-on", title: tx("Left foot lands", "Linker Fuss setzt auf"), target: "contact-l" }, { t: half, kind: "contact-on", title: tx("Right foot lands", "Rechter Fuss setzt auf"), target: "contact-r" }], met,
  };
};
const gaits: ClipDesign[] = [
  gait("walk", tx("Walk in sand", "Gehen im Sand"), tx("Walking through deep sand, in place: two steps per second, the standing foot drifts back under the body as if the player moved ahead at walking pace. The simulator moves the player and sets the rate.", "Gehen durch tiefen Sand, am Ort: zwei Schritte pro Sekunde, der Standfuss wandert unter dem Körper zurück, als ginge die Spielperson im Schritttempo vorwärts. Der Simulator bewegt die Spielperson und bestimmt das Tempo."), 1, ["walk-contact-l", "walk-mid-l", "walk-contact-r", "walk-mid-r"], 0.25, [0, 0.56], 3.5),
  gait("jog", tx("Jog in sand", "Traben im Sand"), tx("An easy jog in sand, in place: flat foot plant a little ahead of the hips, push-off from the ball and a short flight between the steps.", "Lockerer Trab im Sand, am Ort: flacher Fussaufsatz etwas vor der Hüfte, Abdruck vom Ballen und eine kurze Flugphase zwischen den Schritten."), 0.72, ["jog-contact-l", "jog-push-l", "jog-contact-r", "jog-push-r"], 0.17, [0, 0.24], 8),
  gait("run", tx("Run in sand", "Laufen im Sand"), tx("A sprint in sand, in place: forefoot plant under a leaning trunk, the knee drives to the horizontal and the flights are long.", "Sprint im Sand, am Ort: Vorfussaufsatz unter geneigtem Rumpf, das Knie zieht bis in die Waagrechte und die Flugphasen sind lang."), 0.6, ["run-contact-l", "run-push-l", "run-contact-r", "run-push-r"], 0.125, [0, 0.17], 11),
  gait("backpedal", tx("Backpedal in sand", "Rückwärtslaufen im Sand"), tx("Moving backwards with the eyes on the ball, in place: each foot reaches back onto its ball and takes the weight flat while the other swings back low over the sand.", "Rückwärts mit Blick zum Ball, am Ort: jeder Fuss greift auf dem Ballen nach hinten und übernimmt flach das Gewicht, während der andere flach über dem Sand zurückschwingt."), 0.8, ["backpedal-reach-l", "backpedal-mid-l", "backpedal-reach-r", "backpedal-mid-r"], 0.2, [0, 0.4], 7),
];
const crossover = (side: "left" | "right", de: string, s: "l" | "r", o: "l" | "r"): ClipDesign => ({
  id: `crossover-${side}`, title: tx(`Crossover run to the ${side}`, `Kreuzschritt nach ${de}`), description: tx(`The fast way sideways over more than two steps, in place. The hips turn into the run, the far foot crosses in front, the eyes stay on the ball. The simulator moves the player sideways.`, `Der schnelle Weg seitwärts über mehr als zwei Schritte, am Ort. Die Hüfte dreht in Laufrichtung, der ferne Fuss kreuzt vorn, der Blick bleibt beim Ball. Der Simulator bewegt die Spielperson seitwärts.`),
  durationS: 0.44, loop: true, keys: [{ t: 0, pose: `crossover-open-${s}` }, { t: 0.22, pose: `crossover-cross-${s}` }],
  contacts: [[s, [0, 0.22]], [o, [0.22, 0.44]]], phases: [phase("open", 0, 0.22, "Lead foot planted, far foot crosses", "Führfuss steht, ferner Fuss kreuzt"), phase("cross", 0.22, 0.44, "Crossed foot planted, lead foot reaches", "Gekreuzter Fuss steht, Führfuss greift aus")],
  events: [motion(0, "Lead foot plants", "Führfuss setzt auf", `contact-${s}`), motion(0.22, "Crossing foot plants", "Kreuzender Fuss setzt auf", `contact-${o}`)], met: 9,
});
const locomotion: ClipDesign[] = [...gaits, shuffle("left", "links", "", "l", "r"), shuffle("right", "rechts", "-r", "r", "l"), crossover("left", "links", "l", "r"), crossover("right", "rechts", "r", "l")];
const sideSwitchWalk: ClipDesign = {
  id: "side-switch-walk", title: tx("Walk for the side switch", "Gang zum Seitenwechsel"), description: tx("The relaxed walk through deep sand to the other side of the net (every 7 points, every 5 in the deciding set): two steps in 1.1 s, the planted foot stays where it sank in.", "Der lockere Gang durch tiefen Sand auf die andere Netzseite (alle 7 Punkte, im Entscheidungssatz alle 5): zwei Schritte in 1,1 s, der aufgesetzte Fuss bleibt, wo er eingesunken ist."),
  durationS: 1.1, loop: true, plant: true, keys: [{ t: 0, pose: "walk-contact-l" }, { t: 0.275, pose: "walk-mid-l" }, { t: 0.55, pose: "walk-contact-r" }, { t: 0.825, pose: "walk-mid-r" }],
  contacts: [["lb", [0, 0.62]], ["lh", [0, 0.4]], ["rb", [0.55, 1.1], [0, 0.07]], ["rh", [0.55, 0.95]]],
  phases: [phase("left-stance", 0, 0.55, "Left stance", "Linke Standphase"), phase("right-stance", 0.55, 1.1, "Right stance", "Rechte Standphase")],
  events: [{ t: 0, kind: "contact-on", title: tx("Left foot lands", "Linker Fuss setzt auf"), target: "heel-l" }, { t: 0.55, kind: "contact-on", title: tx("Right foot lands", "Rechter Fuss setzt auf"), target: "heel-r" }], met: 3.5, breathing: 0,
};
//#endregion

//#region 💥️Attacks
const SPIKE_H = 0.5;
function attack(id: string, title: T2, description: T2, hit: string, follow: string, anchor: string, en: string, de: string): ClipDesign {
  const j = jump(1.08, SPIKE_H), end = r3(j.land + 0.73);
  const keys: Key[] = [
    { t: 0, pose: "ready" }, { t: 0.35, pose: "approach-step-1" }, { t: 0.7, pose: "approach-step-2" }, { t: 0.92, pose: "approach-plant" }, { t: 1.08, pose: "spike-takeoff" },
    { t: j.at(0.25), pose: "spike-cocked", hipY: j.hip(0.25) }, { t: j.at(0.5), pose: hit, hipY: j.hip(0.5) }, { t: j.at(0.75), pose: follow, hipY: j.hip(0.75) },
    { t: j.land, pose: "spike-landing" }, { t: r3(j.land + 0.23), pose: "landing-absorb" }, { t: end, pose: "ready", dx: 1.834 },
  ];
  return {
    id, title, description, durationS: end, keys,
    contacts: [["l", [0, 0.14], [0.35, 0.8], [0.92, 1.08], [j.land, end]], ["r", [0, 0.45], [0.7, 1.08], [j.land, end]]],
    phases: [phase("approach", 0, 0.92, "Three-step approach (left, right, left)", "Dreischrittanlauf (links, rechts, links)"), phase("plant", 0.92, 1.08, "Plant and take-off", "Stemmen und Absprung"), phase("flight", 1.08, j.land, "Flight", "Flug", true), phase("landing", j.land, end, "Landing and recovery", "Landung und Aufrichten")],
    events: [{ t: 1.08, kind: "contact-off", title: tx("Take-off", "Absprung"), target: "contact-l" }, contact(j.at(0.5), en, de, anchor), { t: j.land, kind: "contact-on", title: tx("Landing", "Landung"), target: "contact-l" }], met: 10,
  };
}
const attacks: ClipDesign[] = [
  attack("approach-spike", tx("Approach and spike", "Anlauf und Angriffsschlag"), tx("The three-step approach through sand (left, long right, left closes), a two-footed take-off, the bow and arrow and the hit at the top of a 0.50 m jump with the open palm at full reach; both feet land together and the knees give deep. On sand the approach is slower and the feet plant flat.", "Der Dreischrittanlauf durch den Sand (links, lang rechts, links schliesst), beidbeiniger Absprung, Bogenspannung und der Schlag am höchsten Punkt eines 0,50-m-Sprungs mit offener Hand in voller Streckung; beide Füsse landen gemeinsam und die Knie geben tief nach. Im Sand ist der Anlauf langsamer und die Füsse setzen flach auf."), "spike-contact", "spike-follow", "contact-hitting-hand", "open palm of the hitting hand", "offene Handfläche der Schlaghand"),
  attack("tip", tx("Tip", "Lob über den Block"), tx("The full spike approach and jump, then the stiff, closed fingertips place the ball softly over the block.", "Voller Angriffsanlauf und Sprung, dann legen die steifen, geschlossenen Fingerspitzen den Ball weich über den Block."), "tip-contact", "soft-follow", "ball-fingers-r", "stiff fingertips", "steife Fingerspitzen"),
  attack("cut-shot", tx("Cut shot", "Cut-Shot"), tx("The full spike approach and jump, then the hand cuts the outside of the ball with the wrist turned in for a sharp cross-court shot along the net.", "Voller Angriffsanlauf und Sprung, dann schneidet die Hand mit eingedrehtem Handgelenk die Aussenseite des Balls für einen scharfen Diagonalball am Netz entlang."), "cut-contact", "soft-follow", "contact-hitting-hand", "palm on the outside of the ball", "Handfläche an der Aussenseite des Balls"),
  attack("roll-shot", tx("Roll shot", "Roll-Shot"), tx("The full spike approach and jump, then the open hand rolls from under the ball over its top with a slow arm for a high, short arc with topspin.", "Voller Angriffsanlauf und Sprung, dann rollt die offene Hand mit langsamem Arm von unten über den Ball für einen hohen, kurzen Bogen mit Vorwärtsdrall."), "roll-contact", "soft-follow", "contact-hitting-hand", "open palm under the ball", "offene Handfläche unter dem Ball"),
  attack("pokey", tx("Pokey", "Pokey"), tx("The full spike approach and jump, then the knuckles of the bent fingers poke the ball over or past the block.", "Voller Angriffsanlauf und Sprung, dann stossen die Knöchel der gebeugten Finger den Ball über oder neben den Block."), "pokey-contact", "soft-follow", "ball-knuckles-r", "knuckles of the bent fingers", "Knöchel der gebeugten Finger"),
];
//#endregion

//#region 🧱️Block
const blockJump: ClipDesign = (() => {
  const j = jump(0.48, 0.4), end = r3(j.land + 0.65);
  return {
    id: "block-jump", title: tx("Block jump", "Blocksprung"), description: tx("From the ready position at the net a quick deep knee bend, a 0.40 m jump straight up out of the sand, the hands reach over the net at the top, and a two-footed landing.", "Aus der Bereitschaft am Netz eine schnelle tiefe Kniebeuge, ein 0,40-m-Sprung senkrecht aus dem Sand, die Hände greifen am höchsten Punkt über das Netz, beidbeinige Landung."),
    durationS: end,
    keys: [{ t: 0, pose: "block-ready" }, { t: 0.3, pose: "block-load" }, { t: 0.48, pose: "block-takeoff" }, { t: j.at(0.25), pose: "block-reach", hipY: j.hip(0.25) }, { t: j.at(0.5), pose: "block-penetrate", hipY: j.hip(0.5) }, { t: j.at(0.75), pose: "block-reach", hipY: j.hip(0.75) }, { t: j.land, pose: "block-landing" }, { t: r3(j.land + 0.22), pose: "block-load" }, { t: end, pose: "block-ready" }],
    contacts: [["l", [0, 0.48], [j.land, end]], ["r", [0, 0.48], [j.land, end]]],
    phases: [phase("load", 0, 0.48, "Load and take-off", "Ausholen und Absprung"), phase("flight", 0.48, j.land, "Flight", "Flug", true), phase("landing", j.land, end, "Landing", "Landung")],
    events: [{ t: 0.48, kind: "contact-off", title: tx("Take-off", "Absprung"), target: "contact-l" }, contact(j.at(0.5), "both palms over the net", "beide Handflächen über dem Netz", "contact-hitting-hand"), contact(j.at(0.5), "left palm over the net", "linke Handfläche über dem Netz", "ball-palm-l"), { t: j.land, kind: "contact-on", title: tx("Landing", "Landung"), target: "contact-l" }], met: 10,
  };
})();
//#endregion

//#region 🎯️Serves
const feetDown = (end: number): ClipDesign["contacts"] => [["l", [0, end]], ["r", [0, end]]];
const floatServe: ClipDesign = {
  id: "float-serve", title: tx("Float serve", "Flatteraufschlag"), description: tx("The standing float serve: a low toss without spin, the weight moves onto the front foot and the firm palm punches the centre of the ball; the hand stops, so the ball flies without spin and wobbles in the wind.", "Der Flatteraufschlag aus dem Stand: ein niedriger Anwurf ohne Drall, das Gewicht geht auf den vorderen Fuss und die feste Handfläche schlägt die Ballmitte; die Hand stoppt, der Ball fliegt ohne Drall und flattert im Wind."),
  durationS: 1.6, keys: [{ t: 0, pose: "serve-stance" }, { t: 0.45, pose: "float-toss" }, { t: 0.85, pose: "float-contact" }, { t: 1, pose: "float-follow" }, { t: 1.6, pose: "ready", dx: 0.14 }],
  contacts: feetDown(1.6), phases: [phase("toss", 0, 0.45, "Toss", "Anwurf"), phase("hit", 0.45, 1, "Hit", "Schlag"), phase("enter", 1, 1.6, "Step into the court", "Schritt ins Feld")],
  events: [motion(0.45, "Ball leaves the tossing hand", "Ball verlässt die Anwurfhand", "ball-palm-l"), contact(0.85, "firm flat palm", "feste flache Handfläche", "contact-hitting-hand")], met: 6,
};
const topspinServe: ClipDesign = {
  id: "topspin-serve", title: tx("Topspin serve", "Topspin-Aufschlag"), description: tx("The standing topspin serve: a high toss, the hitting elbow cocked deep under an arched back, contact at full reach on the toes with the wrist snapping over the ball, and the right foot stepping into the court.", "Der Topspin-Aufschlag aus dem Stand: ein hoher Anwurf, der Schlagellbogen tief gespannt unter gestrecktem Rücken, Treffpunkt in voller Streckung auf den Zehen mit über den Ball klappendem Handgelenk, der rechte Fuss tritt ins Feld."),
  durationS: 1.9, keys: [{ t: 0, pose: "serve-stance" }, { t: 0.5, pose: "topspin-toss" }, { t: 1.05, pose: "topspin-contact" }, { t: 1.3, pose: "topspin-follow" }, { t: 1.9, pose: "ready", dx: 0.4 }],
  contacts: [["l", [0, 1.9]], ["r", [0, 1.12], [1.3, 1.9]]], phases: [phase("toss", 0, 0.5, "Toss", "Anwurf"), phase("hit", 0.5, 1.3, "Hit", "Schlag"), phase("enter", 1.3, 1.9, "Step into the court", "Schritt ins Feld")],
  events: [motion(0.5, "Ball leaves the tossing hand", "Ball verlässt die Anwurfhand", "ball-palm-l"), contact(1.05, "palm with wrist snap", "Handfläche mit Handgelenkeinsatz", "contact-hitting-hand")], met: 7,
};
const jumpServe: ClipDesign = (() => {
  const j = jump(1.25, 0.42), end = r3(j.land + 0.7);
  return {
    id: "jump-serve", title: tx("Jump serve", "Sprungaufschlag"), description: tx("The topspin jump serve: the hitting hand tosses the ball high and ahead on the first step, the approach runs through the sand into a two-footed take-off, and the ball is hit at the top of a 0.42 m jump like a spike; the player lands inside the court.", "Der Sprungaufschlag mit Topspin: die Schlaghand wirft den Ball im ersten Schritt hoch nach vorn, der Anlauf führt durch den Sand in einen beidbeinigen Absprung, und der Ball wird am höchsten Punkt eines 0,42-m-Sprungs wie ein Angriff geschlagen; gelandet wird im Feld."),
    durationS: end,
    keys: [{ t: 0, pose: "jump-serve-stance" }, { t: 0.4, pose: "jump-serve-toss" }, { t: 0.85, pose: "approach-step-2" }, { t: 1.08, pose: "approach-plant" }, { t: 1.25, pose: "spike-takeoff" }, { t: j.at(0.25), pose: "spike-cocked", hipY: j.hip(0.25) }, { t: j.at(0.5), pose: "spike-contact", hipY: j.hip(0.5) }, { t: j.at(0.75), pose: "spike-follow", hipY: j.hip(0.75) }, { t: j.land, pose: "spike-landing" }, { t: r3(j.land + 0.23), pose: "landing-absorb" }, { t: end, pose: "ready", dx: 1.834 }],
    contacts: [["l", [0, 0.16], [0.4, 0.95], [1.08, 1.25], [j.land, end]], ["r", [0, 0.5], [0.85, 1.25], [j.land, end]]],
    phases: [phase("toss", 0, 0.4, "Toss on the first step", "Anwurf im ersten Schritt"), phase("approach", 0.4, 1.25, "Approach and take-off", "Anlauf und Absprung"), phase("flight", 1.25, j.land, "Flight", "Flug", true), phase("landing", j.land, end, "Landing in the court", "Landung im Feld")],
    events: [motion(0.4, "Ball leaves the tossing hand", "Ball verlässt die Anwurfhand", "contact-hitting-hand"), { t: 1.25, kind: "contact-off", title: tx("Take-off", "Absprung"), target: "contact-l" }, contact(j.at(0.5), "open palm of the hitting hand", "offene Handfläche der Schlaghand", "contact-hitting-hand"), { t: j.land, kind: "contact-on", title: tx("Landing", "Landung"), target: "contact-l" }], met: 10,
  };
})();
const jumpFloatServe: ClipDesign = (() => {
  const j = jump(0.94, 0.28), end = r3(j.land + 0.68);
  return {
    id: "jump-float-serve", title: tx("Jump float serve", "Sprungflatteraufschlag"), description: tx("The jump float serve: a short approach with the ball carried in front, a low toss in the step-close, a controlled 0.28 m jump and a firm palm without wrist snap, so the ball floats.", "Der Sprungflatteraufschlag: ein kurzer Anlauf mit dem Ball vor dem Körper, ein niedriger Anwurf im Stemmschritt, ein kontrollierter 0,28-m-Sprung und eine feste Handfläche ohne Handgelenkeinsatz, damit der Ball flattert."),
    durationS: end,
    keys: [{ t: 0, pose: "jump-serve-stance" }, { t: 0.4, pose: "jump-float-carry" }, { t: 0.78, pose: "jump-float-toss" }, { t: 0.94, pose: "jump-float-takeoff" }, { t: j.at(0.5), pose: "jump-float-contact", hipY: j.hip(0.5) }, { t: j.land, pose: "spike-landing", dx: -0.7 }, { t: r3(j.land + 0.22), pose: "landing-absorb", dx: -0.7 }, { t: end, pose: "ready", dx: 1.134 }],
    contacts: [["l", [0, 0.14], [0.4, 0.7], [0.78, 0.94], [j.land, end]], ["r", [0, 0.5], [0.64, 0.94], [j.land, end]]],
    phases: [phase("approach", 0, 0.78, "Short approach", "Kurzer Anlauf"), phase("plant", 0.78, 0.94, "Toss and take-off", "Anwurf und Absprung"), phase("flight", 0.94, j.land, "Flight", "Flug", true), phase("landing", j.land, end, "Landing in the court", "Landung im Feld")],
    events: [motion(0.8, "Ball leaves the tossing hand", "Ball verlässt die Anwurfhand", "ball-palm-l"), { t: 0.94, kind: "contact-off", title: tx("Take-off", "Absprung"), target: "contact-l" }, contact(j.at(0.5), "firm flat palm", "feste flache Handfläche", "contact-hitting-hand"), { t: j.land, kind: "contact-on", title: tx("Landing", "Landung"), target: "contact-l" }], met: 9,
  };
})();
const skyBallServe: ClipDesign = {
  id: "sky-ball-serve", title: tx("Sky ball serve", "Skyball-Aufschlag"), description: tx("The underhand serve of the beach game: side-on to the net, a deep knee bend and a straight backswing, then the legs drive up and the heel of the fist hits the ball from below at waist height, 15 m and more up into sun and wind.", "Der Aufschlag von unten des Beachspiels: seitlich zum Netz, tiefe Kniebeuge und gestrecktes Ausholen, dann drücken die Beine hoch und der Handballen der Faust trifft den Ball von unten in Hüfthöhe, 15 m und mehr hinauf in Sonne und Wind."),
  durationS: 1.5, keys: [{ t: 0, pose: "skyball-stance" }, { t: 0.42, pose: "skyball-backswing" }, { t: 0.62, pose: "skyball-contact" }, { t: 0.85, pose: "skyball-follow" }, { t: 1.5, pose: "ready" }],
  contacts: feetDown(1.5), phases: [phase("backswing", 0, 0.42, "Backswing", "Ausholen"), phase("hit", 0.42, 0.85, "Hit and follow-through", "Schlag und Durchschwung"), phase("enter", 0.85, 1.5, "Turn into the court", "Drehen ins Feld")],
  events: [motion(0.58, "Ball leaves the holding hand", "Ball verlässt die Haltehand", "ball-palm-l"), contact(0.62, "heel of the fist from below", "Handballen der Faust von unten", "contact-hitting-hand")], met: 7,
};
//#endregion

//#region 🤲️Setting, passing, defence
const overhandSet: ClipDesign = {
  id: "overhand-set", title: tx("Hand set", "Oberes Zuspiel"), description: tx("The hand set of the sand game: square to the target under the ball, the ball sinks into all ten fingers above the forehead and leaves without spin as legs and arms extend together; the contact is longer than indoors.", "Das obere Zuspiel des Sandspiels: frontal zum Ziel unter dem Ball, der Ball sinkt über der Stirn in alle zehn Finger und verlässt sie ohne Drall, während Beine und Arme sich gemeinsam strecken; der Kontakt ist länger als in der Halle."),
  durationS: 1.2, keys: [{ t: 0, pose: "ready" }, { t: 0.3, pose: "set-ready" }, { t: 0.5, pose: "set-contact" }, { t: 0.64, pose: "set-release" }, { t: 1.2, pose: "ready" }],
  contacts: feetDown(1.2), phases: [phase("under", 0, 0.5, "Get under the ball", "Unter den Ball"), phase("set", 0.5, 0.64, "Ball in the hands", "Ball in den Händen"), phase("recover", 0.64, 1.2, "Recover", "Zurück in die Bereitschaft")],
  events: [contact(0.5, "all ten finger pads (ball enters the hands)", "alle zehn Fingerkuppen (Ball kommt in die Hände)", "contact-hands"), motion(0.64, "Ball leaves the fingers", "Ball verlässt die Finger", "contact-hands")], met: 7,
};
const backSet: ClipDesign = {
  id: "back-set", title: tx("Back set", "Zuspiel über Kopf nach hinten"), description: tx("The hand set played backwards over the head: the same start as the forward set so it cannot be read, the hips move under the ball, and legs, back and arms extend up and back; the ball leaves without spin along the line of the shoulders.", "Das obere Zuspiel rückwärts über den Kopf: derselbe Beginn wie beim Zuspiel nach vorn, damit es nicht lesbar ist, die Hüfte schiebt unter den Ball, und Beine, Rücken und Arme strecken sich nach oben hinten; der Ball verlässt die Finger ohne Drall in der Schulterachse."),
  durationS: 1.25, keys: [{ t: 0, pose: "ready" }, { t: 0.3, pose: "set-ready" }, { t: 0.5, pose: "back-set-contact" }, { t: 0.66, pose: "back-set-release" }, { t: 1.25, pose: "ready" }],
  contacts: feetDown(1.25), phases: [phase("under", 0, 0.5, "Get under the ball", "Unter den Ball"), phase("set", 0.5, 0.66, "Ball in the hands", "Ball in den Händen"), phase("recover", 0.66, 1.25, "Recover", "Zurück in die Bereitschaft")],
  events: [contact(0.5, "all ten finger pads (ball enters the hands)", "alle zehn Fingerkuppen (Ball kommt in die Hände)", "contact-hands"), motion(0.66, "Ball leaves the fingers", "Ball verlässt die Finger", "contact-hands")], met: 7,
};
const bumpSet: ClipDesign = {
  id: "bump-set", title: tx("Bump set", "Baggerzuspiel"), description: tx("The forearm set, the safe set in wind: facing the target, a nearly level platform at waist height and the legs lifting the ball high along the net.", "Das Zuspiel im Bagger, das sichere Zuspiel bei Wind: zum Ziel gerichtet, ein fast waagrechtes Spielbrett in Hüfthöhe, und die Beine heben den Ball hoch am Netz entlang."),
  durationS: 1.2, keys: [{ t: 0, pose: "ready" }, { t: 0.28, pose: "platform-low" }, { t: 0.5, pose: "bump-set-contact" }, { t: 0.72, pose: "bump-set-follow" }, { t: 1.2, pose: "ready" }],
  contacts: feetDown(1.2), phases: [phase("under", 0, 0.5, "Get under the ball", "Unter den Ball"), phase("lift", 0.5, 0.72, "Lift with the legs", "Heben mit den Beinen"), phase("recover", 0.72, 1.2, "Recover", "Zurück in die Bereitschaft")],
  events: [contact(0.5, "forearm platform", "Unterarm-Spielbrett", "contact-platform")], met: 7,
};
const forearmPass: ClipDesign = {
  id: "forearm-pass", title: tx("Forearm pass", "Annahme im Bagger"), description: tx("The serve reception: from the ready stance the platform forms low, meets the ball quietly in front of the body and the legs carry it a little towards the target.", "Die Annahme des Aufschlags: aus der Bereitschaftsstellung formt sich das Spielbrett tief, trifft den Ball ruhig vor dem Körper, und die Beine tragen ihn ein wenig zum Ziel."),
  durationS: 1.05, keys: [{ t: 0, pose: "ready" }, { t: 0.25, pose: "platform-low" }, { t: 0.42, pose: "pass-contact" }, { t: 0.62, pose: "pass-follow" }, { t: 1.05, pose: "ready" }],
  contacts: feetDown(1.05), phases: [phase("form", 0, 0.42, "Form the platform", "Spielbrett formen"), phase("pass", 0.42, 0.62, "Pass", "Annahme"), phase("recover", 0.62, 1.05, "Recover", "Zurück in die Bereitschaft")],
  events: [contact(0.42, "forearm platform", "Unterarm-Spielbrett", "contact-platform")], met: 7,
};
const dig: ClipDesign = {
  id: "dig", title: tx("Dig", "Abwehr"), description: tx("The defence of a hard-driven ball: a long step to the left into the sand, the platform low beside the knee under the ball, and the push back to the middle. Mirrored it digs to the right.", "Die Abwehr eines hart geschlagenen Balls: ein langer Schritt nach links in den Sand, das Spielbrett tief neben dem Knie unter dem Ball, und der Abdruck zurück zur Mitte. Gespiegelt geht die Abwehr nach rechts."),
  durationS: 1.05, keys: [{ t: 0, pose: "ready" }, { t: 0.24, pose: "dig-lunge" }, { t: 0.38, pose: "dig-contact" }, { t: 0.62, pose: "dig-recover" }, { t: 1.05, pose: "ready" }],
  contacts: [["r", [0, 1.05]], ["l", [0, 0.08], [0.22, 0.7], [0.92, 1.05]]], phases: [phase("lunge", 0, 0.38, "Lunge", "Ausfallschritt"), phase("recover", 0.38, 1.05, "Recover", "Aufrichten")],
  events: [contact(0.38, "forearm platform", "Unterarm-Spielbrett", "contact-platform")], met: 9,
};
const sprawl: ClipDesign = {
  id: "sprawl", title: tx("Sprawl", "Hechtbagger"), description: tx("The emergency play on a short ball: a long step ahead, the chest drops over the front knee while the platform lifts the ball a hand above the sand, the body slides out flat on the chest, pushes up over hands and knees and returns to the ready stance.", "Das Notspiel auf einen kurzen Ball: ein langer Schritt nach vorn, die Brust fällt über das vordere Knie, während das Spielbrett den Ball eine Handbreit über dem Sand hebt, der Körper gleitet flach auf die Brust aus, drückt sich über Hände und Knie hoch und kehrt in die Bereitschaftsstellung zurück."),
  durationS: 2.05, keys: [{ t: 0, pose: "ready" }, { t: 0.22, pose: "sprawl-lunge" }, { t: 0.38, pose: "sprawl-contact" }, { t: 0.66, pose: "sprawl-down" }, { t: 1.15, pose: "sprawl-kneel" }, { t: 1.6, pose: "landing-absorb", dx: -0.9 }, { t: 2.05, pose: "ready", dx: 0.934 }],
  contacts: [["r", [0, 0.3], [1.4, 2.05]], ["l", [0, 0.06], [0.2, 0.56], [1.4, 2.05]], ["sternum", [0.56, 1]], ["knee-l", [0.56, 1.45]], ["knee-r", [0.3, 1.45]], ["palm-l", [0.6, 1.4]], ["palm-r", [0.6, 1.4]]],
  phases: [phase("lunge", 0, 0.38, "Lunge to the ball", "Ausfallschritt zum Ball"), phase("slide", 0.38, 0.66, "Slide out on the chest", "Ausgleiten auf die Brust"), phase("up", 0.66, 2.05, "Get up", "Aufstehen")],
  events: [contact(0.38, "forearm platform", "Unterarm-Spielbrett", "contact-platform"), { t: 0.56, kind: "contact-on", title: tx("Chest meets the sand", "Brust trifft den Sand"), target: "sternum" }], met: 9,
};
const sandDive: ClipDesign = {
  id: "sand-dive", title: tx("Sand dive", "Sandhecht"), description: tx("The full-stretch dive only sand allows: a hard step, the left leg pushes the body flat over the sand, the extended right forearm gets under the ball in flight, the chest lands first with the back arched while the left hand brakes, and the player is up again within two seconds.", "Der Hechtsprung in voller Streckung, den nur der Sand erlaubt: ein harter Schritt, das linke Bein drückt den Körper flach über den Sand, der gestreckte rechte Unterarm kommt im Flug unter den Ball, die Brust landet zuerst mit gespanntem Rücken, die linke Hand bremst, und nach zwei Sekunden steht die Spielperson wieder."),
  durationS: 2.4, keys: [{ t: 0, pose: "ready" }, { t: 0.22, pose: "dive-drive" }, { t: 0.4, pose: "dive-push" }, { t: 0.54, pose: "dive-flight" }, { t: 0.68, pose: "dive-landing" }, { t: 0.92, pose: "sprawl-down", dx: 0.6 }, { t: 1.45, pose: "sprawl-kneel", dx: 0.6 }, { t: 1.9, pose: "landing-absorb", dx: -0.1 }, { t: 2.4, pose: "ready", dx: 1.734 }],
  contacts: [["r", [0, 0.26], [1.75, 2.4]], ["l", [0, 0.06], [0.2, 0.4], [1.75, 2.4]], ["sternum", [0.68, 1.25]], ["palm-l", [0.68, 1.75]], ["knee-l", [0.9, 1.8]], ["knee-r", [0.9, 1.8]], ["palm-r", [0.9, 1.75]]],
  phases: [phase("drive", 0, 0.4, "Drive and push-off", "Antritt und Abdruck"), phase("flight", 0.4, 0.68, "Flight", "Flug", true), phase("slide", 0.68, 0.92, "Landing and slide", "Landung und Ausgleiten"), phase("up", 0.92, 2.4, "Get up", "Aufstehen")],
  events: [{ t: 0.4, kind: "contact-off", title: tx("Push-off", "Abdruck"), target: "contact-l" }, contact(0.54, "extended right forearm in flight", "gestreckter rechter Unterarm im Flug", "contact-platform"), { t: 0.68, kind: "contact-on", title: tx("Chest meets the sand", "Brust trifft den Sand"), target: "sternum" }], met: 10,
};
//#endregion

//#region 🤘️Signals and celebration
const handSignal: ClipDesign = {
  id: "hand-signal", title: tx("Block signals behind the back", "Blockzeichen hinter dem Rücken"), description: tx("Before the serve the player at the net shows the partner the block plan with both hands behind the back, hidden from the opponents: one finger for the line, two fingers for the angle, an open hand for blocking the ball, a fist for no block; each hand speaks for the attacker on its side. The clip shows the four signals in turn, each held for 0.6 s.", "Vor dem Aufschlag zeigt die Person am Netz dem Partner mit beiden Händen hinter dem Rücken, verdeckt vor den Gegnern, den Blockplan: ein Finger für die Linie, zwei Finger für die Diagonale, die offene Hand für den Block auf den Ball, die Faust für keinen Block; jede Hand gilt für den Angreifer auf ihrer Seite. Der Clip zeigt die vier Zeichen nacheinander, jedes 0,6 s gehalten."),
  durationS: 5,
  keys: [{ t: 0, pose: "standing" }, { t: 0.5, pose: "signal-no-block", ease: "linear" }, { t: 0.9, pose: "signal-line", ease: "linear" }, { t: 1.5, pose: "signal-line", ease: "linear" }, { t: 1.9, pose: "signal-angle", ease: "linear" }, { t: 2.5, pose: "signal-angle", ease: "linear" }, { t: 2.9, pose: "signal-ball", ease: "linear" }, { t: 3.5, pose: "signal-ball", ease: "linear" }, { t: 3.9, pose: "signal-no-block", ease: "linear" }, { t: 4.5, pose: "signal-no-block" }, { t: 5, pose: "block-ready" }],
  contacts: feetDown(5),
  phases: [phase("reach-back", 0, 0.9, "Hands go behind the back", "Hände gehen hinter den Rücken"), phase("line", 0.9, 1.7, "One finger: line", "Ein Finger: Linie"), phase("angle", 1.7, 2.7, "Two fingers: angle", "Zwei Finger: Diagonale"), phase("ball", 2.7, 3.7, "Open hand: ball", "Offene Hand: Ball"), phase("no-block", 3.7, 4.5, "Fist: no block", "Faust: kein Block"), phase("to-the-net", 4.5, 5, "Hands up at the net", "Hände hoch am Netz")],
  events: [motion(0.9, "Signal: line", "Zeichen: Linie"), motion(1.9, "Signal: angle", "Zeichen: Diagonale"), motion(2.9, "Signal: ball", "Zeichen: Ball"), motion(3.9, "Signal: no block", "Zeichen: kein Block")], met: 2.5,
};
const celebrate: ClipDesign = {
  id: "celebrate", title: tx("Celebration", "Jubel"), description: tx("After the point: a wind-up, the fist pump with the right hand, then both arms up in a V before the player stands at ease.", "Nach dem Punkt: Ausholen, die Jubelfaust mit der rechten Hand, dann beide Arme zum V erhoben, bevor die Spielperson locker steht."),
  durationS: 2.4, keys: [{ t: 0, pose: "ready" }, { t: 0.25, pose: "celebrate-crouch" }, { t: 0.55, pose: "celebrate-pump" }, { t: 0.85, pose: "celebrate-pump", dy: -0.02 }, { t: 1.25, pose: "celebrate-arms-up" }, { t: 1.8, pose: "celebrate-arms-up", dy: -0.01 }, { t: 2.4, pose: "standing" }],
  contacts: feetDown(2.4), phases: [phase("pump", 0, 0.85, "Fist pump", "Jubelfaust"), phase("arms-up", 0.85, 1.8, "Arms up", "Arme hoch"), phase("ease", 1.8, 2.4, "Stand at ease", "Locker stehen")], events: [], met: 6,
};
//#endregion

export const clipDesigns: ClipDesign[] = [readyStance, ...locomotion, ...attacks, blockJump, floatServe, topspinServe, jumpServe, jumpFloatServe, skyBallServe, overhandSet, backSet, bumpSet, forearmPass, dig, sprawl, sandDive, handSignal, celebrate, sideSwitchWalk];
