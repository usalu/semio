/** 🔄️ Rotation systems of volleyball: positions 1 to 6, rotation on side-out, the FIVB overlap rule, libero replacement, the formations of the catalog and the projection "where do I start, where do I go next".
 *
 * Pure and deterministic. Frame (shared with the court catalog): metres, origin at the court centre on the floor, x toward the opponent (net at x = 0, our half x in [-length/2, 0]), y up, z to the right of a player on our side facing the net. Points are foot positions on the floor (`y = 0`). Zones: front 4 (left, z < 0), 3, 2 (right, z > 0); back 5, 6, 1. Rotation `Sk` is named by the setter zone `k`; a side-out moves every player one zone clockwise (2 to 1, 1 to 6, 6 to 5, 5 to 4, 4 to 3, 3 to 2), so `S1` is followed by `S6`.
 *
 * @see https://www.fivb.com — FIVB Official Volleyball Rules 2021-2024, Rule 7.4 positions and Rule 7.6 rotation, Rule 19 libero (verify the numbers against the edition in force)
 * @see ../../🧬️schema/🔄️rotation/🔣️.json — the schema of the catalog data
 * @see ../../🗂️catalog/🔄️systems — the 5-1 and the beach pair data */
import beachData from "../../🗂️catalog/🔄️systems/beach-2/🔣️.json" with { type: "json" };
import fiveOneData from "../../🗂️catalog/🔄️systems/5-1/🔣️.json" with { type: "json" };
import type { Vec3 } from "../📐️units/🟦️.ts";

/** 🌐️ A text in both supported languages; there is no default language. */
export interface Text {
  readonly en: string;
  readonly de: string;
}

/** 🎭️ A role id of the 5-1 (`S`, `OPP`, `OH1`, `OH2`, `MB1`, `MB2`, `L`) or of the beach pair (`P1`, `P2`). */
export type RoleId = "S" | "OPP" | "OH1" | "OH2" | "MB1" | "MB2" | "L" | "P1" | "P2";

/** 🔢️ A zone of the indoor court. */
export type Zone = 1 | 2 | 3 | 4 | 5 | 6;

/** 🔄️ A rotation: the setter zone `k` of `Sk` (5-1) or the player `k` who serves next (beach). */
export type Rotation = 1 | 2 | 3 | 4 | 5 | 6;

/** ⏱️ A phase of a rally from the point of view of our team. */
export type Phase = "receive" | "serve" | "base-defense" | "attack" | "transition";

/** 📍️ A foot position on the floor of our half. */
export interface Foot {
  readonly x: number;
  readonly z: number;
}

/** 📍️ Foot positions of the roles on the court; a role that is off the court is absent. */
export type Positions = Partial<Record<RoleId, Vec3>>;

/** 🎭️ A role of a system. */
export interface Role {
  readonly id: RoleId;
  readonly kind: "setter" | "opposite" | "outside" | "middle" | "libero" | "player";
  readonly name: Text;
  readonly job?: Text;
}

/** 🎯️ A role-based switch target of one phase. */
export interface Slot {
  readonly at: Foot;
  readonly name: Text;
  readonly why: Text;
}

/** 🔄️ One rotation of a system with its two explicit formations. */
export interface RotationData {
  readonly id: Rotation;
  readonly name: string;
  readonly lineup?: Readonly<Record<string, RoleId>>;
  readonly receive: Readonly<Partial<Record<RoleId, Foot>>>;
  readonly serve: Readonly<Partial<Record<RoleId, Foot>>>;
  readonly why: { readonly receive: Readonly<Partial<Record<RoleId, Text>>>; readonly serve: Readonly<Partial<Record<RoleId, Text>>> };
}

/** 🤟️ A beach hand signal. */
export interface Signal {
  readonly id: string;
  readonly gesture: Text;
  readonly meaning: Text;
}

/** 🏐️ A rotation system (the typed twin of `semio.volleyball.rotation/v1#/$defs/System`). */
export interface RotationSystem {
  readonly id: "5-1" | "beach-2";
  readonly discipline: "indoor" | "beach";
  readonly court: "indoor" | "beach";
  readonly title: Text;
  readonly summary: Text;
  readonly roles: readonly Role[];
  readonly zoneOrder?: readonly RoleId[];
  readonly libero?: { readonly role: "L"; readonly replaces: readonly RoleId[]; readonly rows: readonly ["back"]; readonly serves?: boolean };
  readonly rotations: readonly RotationData[];
  readonly switches: Readonly<Record<"base-defense" | "attack" | "transition", Readonly<Record<string, Slot>>>>;
  readonly sideSwitch?: { readonly everyPointsSets1And2: number; readonly everyPointsDecidingSet: number };
  readonly signals?: readonly Signal[];
}

/** 🏐️ The 5-1 system. */
export const FIVE_ONE = (fiveOneData as unknown as { system: RotationSystem }).system;

/** 🏖️ The beach pair. */
export const BEACH_PAIR = (beachData as unknown as { system: RotationSystem }).system;

/** 🗂️ Every system by id. */
export const SYSTEMS: Readonly<Record<RotationSystem["id"], RotationSystem>> = { "5-1": FIVE_ONE, "beach-2": BEACH_PAIR };

/** 🔎️ The system with this id. */
export const systemById = (id: RotationSystem["id"]): RotationSystem => SYSTEMS[id];

/** 🧱️ The front-row zones. */
export const FRONT_ZONES: readonly Zone[] = [4, 3, 2];

/** 🧱️ The back-row zones. */
export const BACK_ZONES: readonly Zone[] = [5, 6, 1];

/** 🧱️ Every zone, 1 to 6. */
export const ZONES: readonly Zone[] = [1, 2, 3, 4, 5, 6];

/** 🧱️ Every rotation of the 5-1 in the order in which side-outs visit them. */
export const ROTATION_CYCLE: readonly Rotation[] = [1, 6, 5, 4, 3, 2];

/** 🧱️ The rectangle of our half court. */
export interface Half {
  readonly xMin: number;
  readonly xMax: number;
  readonly zMin: number;
  readonly zMax: number;
}

/** 🧱️ Own half of an indoor court: 9 m deep, 9 m wide. */
export const INDOOR_HALF: Half = { xMin: -9, xMax: 0, zMin: -4.5, zMax: 4.5 };

/** 🧱️ Own half of a beach court: 8 m deep, 8 m wide. */
export const BEACH_HALF: Half = { xMin: -8, xMax: 0, zMin: -4, zMax: 4 };

const PHASE_AFTER: Readonly<Record<Phase, Phase>> = { receive: "attack", serve: "base-defense", "base-defense": "transition", transition: "attack", attack: "base-defense" };
const FRONT_BACK: readonly (readonly [Zone, Zone])[] = [[2, 1], [3, 6], [4, 5]];
const LEFT_RIGHT: readonly (readonly [Zone, Zone])[] = [[4, 3], [3, 2], [5, 6], [6, 1]];
const floor = (p: Foot): Vec3 => ({ x: p.x, y: 0, z: p.z });
const text = (en: string, de: string): Text => ({ en, de });
const isRotation = (n: number): n is Rotation => Number.isInteger(n) && n >= 1 && n <= 6;
const kindOf = (system: RotationSystem, role: RoleId) => system.roles.find((r) => r.id === role)!.kind;

/** ↩️ The rotation after a side-out: every player moves one zone clockwise, so the setter zone drops by one (`S1` → `S6`). */
export const rotate = (rotation: Rotation): Rotation => (rotation === 1 ? 6 : ((rotation - 1) as Rotation));

/** ↩️ The rotation after a side-out in any system: indoor rotates clockwise, the beach pair alternates the server. */
export const nextRotation = (system: RotationSystem, rotation: Rotation): Rotation => (system.discipline === "indoor" ? rotate(rotation) : ((3 - rotation) as Rotation));

/** 🏷️ The name of a rotation, `S1`..`S6` (5-1) or `P1`, `P2` (beach). */
export const rotationName = (system: RotationSystem, rotation: Rotation): string => system.rotations.find((r) => r.id === rotation)!.name;

/** 🧱️ The row of a zone. */
export const rowOf = (zone: Zone): "front" | "back" => (zone === 2 || zone === 3 || zone === 4 ? "front" : "back");

/** 🧭️ The role in each zone of rotation `Sk` before the libero swap: zone `z` holds `zoneOrder[(z − k) mod 6]`. */
export const lineup = (system: RotationSystem, rotation: Rotation): Record<Zone, RoleId> => {
  const order = system.zoneOrder!;
  return Object.fromEntries(ZONES.map((z) => [z, order[(z - rotation + 6) % 6]!])) as Record<Zone, RoleId>;
};

/** 🧢️ The role in each zone with the libero replacing the back-row middle blocker. The middle blocker in zone 1 serves, so in the `serve` phase the libero does not replace him. */
export const courtLineup = (system: RotationSystem, rotation: Rotation, phase: Phase): Record<Zone, RoleId> => {
  const base = lineup(system, rotation);
  const replaced = new Set(system.libero!.replaces);
  return Object.fromEntries(ZONES.map((z) => [z, replaced.has(base[z]) && rowOf(z) === "back" && !(phase === "serve" && z === 1) ? system.libero!.role : base[z]])) as Record<Zone, RoleId>;
};

/** 🔢️ The zone a role stands in (the zone of the replaced middle blocker for the libero), or `undefined` when the role is off the court. */
export const zoneOf = (system: RotationSystem, rotation: Rotation, role: RoleId, phase: Phase): Zone | undefined => ZONES.find((z) => courtLineup(system, rotation, phase)[z] === role);

/** 🚫️ A violation of the positional rules. */
export interface Violation {
  readonly rule: "front-back" | "left-right" | "out-of-court";
  readonly roles: readonly RoleId[];
}

/** 🔑️ A stable string of a violation, `rule:role[:role]`, as the Python oracle writes it. */
export const violationKey = (v: Violation): string => `${v.rule}:${v.roles.join(":")}`;

/** ⚖️ Options of the positional check. */
export interface OverlapOptions {
  readonly margin?: number;
  readonly system?: RotationSystem;
  readonly half?: Half;
}

/** ⚖️ The violations of FIVB Rule 7.4 (2025-2028) for the RECEIVING team at the moment of the service hit, sorted by key; the serving team is free and is checked only by `serveViolations`. Feet decide: a front-row player must be strictly closer to the net than the back-row player of the same lane (2 vs 1, 3 vs 6, 4 vs 5), and the players of a row must stand in the order 4 < 3 < 2 and 5 < 6 < 1 from left (z < 0) to right. All six must also stand inside their half. The libero is in the line-up exactly when `L` has a position. A pair is legal only if the difference exceeds `margin` (default 0). */
export const overlapViolations = (positions: Readonly<Partial<Record<RoleId, Foot>>>, rotation: Rotation, options: OverlapOptions = {}): Violation[] => {
  const { margin = 0, system = FIVE_ONE, half = INDOOR_HALF } = options;
  const zones = lineup(system, rotation);
  const replaced = new Set(system.libero!.replaces);
  const zoneRole = (z: Zone): RoleId => (positions.L && replaced.has(zones[z]) && rowOf(z) === "back" ? "L" : zones[z]);
  const out: Violation[] = [];
  for (const [role, p] of Object.entries(positions) as [RoleId, Foot][])
    if ((p.x < half.xMin || p.x > half.xMax || p.z < half.zMin || p.z > half.zMax)) out.push({ rule: "out-of-court", roles: [role] });
  const pair = (rule: Violation["rule"], a: Zone, b: Zone, legal: (pa: Foot, pb: Foot) => boolean) => {
    const ra = zoneRole(a);
    const rb = zoneRole(b);
    const pa = positions[ra];
    const pb = positions[rb];
    if (!pa || !pb) return;
    if (!legal(pa, pb)) out.push({ rule, roles: [ra, rb] });
  };
  for (const [front, back] of FRONT_BACK) pair("front-back", front, back, (pa, pb) => pa.x > pb.x + margin);
  for (const [left, right] of LEFT_RIGHT) pair("left-right", left, right, (pa, pb) => pa.z < pb.z - margin);
  return out.sort((a, b) => (violationKey(a) < violationKey(b) ? -1 : violationKey(a) > violationKey(b) ? 1 : 0));
};

/** ⚖️ The positional violations that apply to every team: only the court boundary (a team stands inside its half; there is no overlap rule on sand and the serving team is free); `exempt` is the server behind the end line. */
export const courtViolations = (positions: Readonly<Partial<Record<RoleId, Foot>>>, half: Half = BEACH_HALF, exempt?: RoleId): Violation[] =>
  (Object.entries(positions) as [RoleId, Foot][])
    .filter(([role, p]) => role !== exempt && (p.x < half.xMin || p.x > half.xMax || p.z < half.zMin || p.z > half.zMax))
    .map(([role]) => ({ rule: "out-of-court" as const, roles: [role] }));

/** 🎾️ The server of a rotation: the player in zone 1, who serves from behind the end line. */
export const serverOf = (system: RotationSystem, rotation: Rotation): RoleId => (system.discipline === "indoor" ? lineup(system, rotation)[1] : (`P${rotation}` as RoleId));

/** ⚖️ The violations of our SERVING team at the service hit: it is free of the rotational order (FIVB 2025-2028, rule 7.4), so only the court boundary applies, and the server stands behind the end line. */
export const serveViolations = (system: RotationSystem, positions: Readonly<Partial<Record<RoleId, Foot>>>, rotation: Rotation): Violation[] =>
  courtViolations(positions, system.discipline === "indoor" ? INDOOR_HALF : BEACH_HALF, serverOf(system, rotation)).sort((a, b) => (violationKey(a) < violationKey(b) ? -1 : 1));

/** 🔑️ The slot key of a role: `<kind>-<row>` (`libero-back` for the libero). */
const slotKey = (system: RotationSystem, role: RoleId, zone: Zone): string => {
  const kind = kindOf(system, role);
  return kind === "libero" ? "libero-back" : `${kind}-${rowOf(zone)}`;
};

/** 🏖️ The context of a rally for a beach pair. */
export interface RallyContext {
  readonly serving?: boolean;
  readonly passer?: RoleId;
}

const beachSlots = (rotation: Rotation, phase: Phase, context: RallyContext): Partial<Record<RoleId, string>> => {
  const server: RoleId = rotation === 1 ? "P1" : "P2";
  const other: RoleId = rotation === 1 ? "P2" : "P1";
  if (phase === "base-defense") return { [server]: "defender", [other]: "blocker" };
  const passer: RoleId = context.passer ?? (context.serving ? server : "P1");
  return { [passer]: "hitter", [passer === "P1" ? "P2" : "P1"]: "setter" };
};

/** 📍️ The foot positions of every role on the court in one phase of one rotation. `receive` is the legal start formation of the receiving team (rule 7.4), `serve` is our free serving formation (base defence pre-positioned, the setter already releasing); `base-defense`, `attack` and `transition` are the role-based switch targets (for the beach pair `context` names who passes). */
export const formation = (system: RotationSystem, rotation: Rotation, phase: Phase, context: RallyContext = {}): Positions => {
  const data = system.rotations.find((r) => r.id === rotation)!;
  if (phase === "receive" || phase === "serve") return Object.fromEntries(Object.entries(data[phase]).map(([role, p]) => [role, floor(p!)])) as Positions;
  if (system.discipline === "beach") return Object.fromEntries(Object.entries(beachSlots(rotation, phase, context)).map(([role, key]) => [role, floor(system.switches[phase][key]!.at)])) as Positions;
  const zones = courtLineup(system, rotation, phase);
  return Object.fromEntries(ZONES.map((z) => [zones[z], floor(system.switches[phase][slotKey(system, zones[z], z)]!.at)])) as Positions;
};

/** 🧭️ A waypoint of a path hint. */
export interface PathHint {
  readonly phase: Phase;
  readonly at: Vec3;
  readonly name?: Text;
}

/** 🧭️ The state a player asks about. */
export interface PlayerState extends RallyContext {
  readonly rotation: Rotation;
  readonly phase: Phase;
}

/** 👤️ What one role sees: where it starts, where it goes next and why. */
export interface PlayerView {
  readonly role: RoleId;
  readonly rotation: Rotation;
  readonly phase: Phase;
  readonly next: Phase;
  readonly onCourt: boolean;
  readonly zone?: Zone;
  readonly start?: Vec3;
  readonly target?: Vec3;
  readonly path: readonly PathHint[];
  readonly explanation: Text;
  readonly nextExplanation?: Text;
  readonly substitute?: RoleId;
  readonly afterSideOut?: { readonly rotation: Rotation; readonly phase: "serve"; readonly start?: Vec3; readonly explanation?: Text };
}

const SWAP_OUT: Text = text(
  "The libero replaces you in the back row. Wait at the libero replacement zone beside your bench; you return for the libero when the rotation brings you to the front row (zone 4) or when you have to serve.",
  "Der Libero ersetzt dich in der Hinterreihe. Warte in der Liberoeinwechselzone neben deiner Bank; du kommst für den Libero zurück, wenn dich die Rotation in die Vorderreihe (Zone 4) bringt oder du aufschlagen musst.",
);
const SWAP_BENCH: Text = text(
  "The middle blocker plays in the front row (or is about to serve), so you are off the court: the libero never plays in the front row. You replace him as soon as he is in the back row.",
  "Der Mittelblocker spielt in der Vorderreihe (oder schlägt gleich auf), also bist du nicht im Feld: Der Libero spielt nie in der Vorderreihe. Du ersetzt ihn, sobald er in der Hinterreihe steht.",
);

const explain = (system: RotationSystem, rotation: Rotation, role: RoleId, phase: Phase, context: RallyContext): { name?: Text; why?: Text } => {
  const data = system.rotations.find((r) => r.id === rotation)!;
  if (phase === "receive" || phase === "serve") return { why: data.why[phase][role] };
  if (system.discipline === "beach") {
    const slot = system.switches[phase][beachSlots(rotation, phase, context)[role]!]!;
    return { name: slot.name, why: slot.why };
  }
  const zone = zoneOf(system, rotation, role, phase);
  const slot = zone ? system.switches[phase][slotKey(system, role, zone)] : undefined;
  return { name: slot?.name, why: slot?.why };
};

/** 👤️ Answers "where do I start and where do I go next" for one role: the start position of the current phase, the target of the next one (`receive` → `attack` via `transition`, `serve` → `base-defense` → `transition` → `attack` → `base-defense`), the waypoints, and why. For a role that is off the court (the libero swap) the view says who replaced whom. */
export const playerView = (system: RotationSystem, role: RoleId, state: PlayerState): PlayerView => {
  const { rotation, phase } = state;
  const next = PHASE_AFTER[phase];
  const here = formation(system, rotation, phase, state)[role];
  const there = formation(system, rotation, next, state)[role];
  const sideOut = nextRotation(system, rotation);
  const serveStart = formation(system, sideOut, "serve")[role];
  const afterSideOut = { rotation: sideOut, phase: "serve" as const, start: serveStart, explanation: system.rotations.find((r) => r.id === sideOut)!.why.serve[role] };
  if (!here) {
    const indoor = system.discipline === "indoor";
    const libero = indoor && kindOf(system, role) === "libero";
    return { role, rotation, phase, next, onCourt: false, path: [], explanation: libero ? SWAP_BENCH : SWAP_OUT, substitute: libero ? undefined : system.libero?.role, afterSideOut };
  }
  const via: Phase[] = phase === "receive" ? ["receive", "transition", "attack"] : [phase, next];
  const path = via.map((p): PathHint => ({ phase: p, at: formation(system, rotation, p, state)[role] ?? here, name: explain(system, rotation, role, p, state).name }));
  const zone = system.discipline === "indoor" ? zoneOf(system, rotation, role, phase) : undefined;
  return { role, rotation, phase, next, onCourt: true, zone, start: here, target: there, path, explanation: explain(system, rotation, role, phase, state).why!, nextExplanation: explain(system, rotation, role, next, state).why, afterSideOut };
};

/** 🔁️ Whether a team must switch sides after this point of the beach match: after every `everyPointsSets1And2` total points in sets 1 and 2 and every `everyPointsDecidingSet` points in set 3. */
export const sideSwitchDue = (system: RotationSystem, totalPoints: number, set: number): boolean => {
  const rule = system.sideSwitch!;
  const every = set >= 3 ? rule.everyPointsDecidingSet : rule.everyPointsSets1And2;
  return totalPoints > 0 && totalPoints % every === 0;
};

/** 🧪️ Whether a number is a valid indoor rotation. */
export const validRotation = isRotation;
