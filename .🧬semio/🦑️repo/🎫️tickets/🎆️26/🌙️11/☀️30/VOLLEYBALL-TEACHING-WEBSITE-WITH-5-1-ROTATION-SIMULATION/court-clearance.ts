import { Vector2 } from "three";
import { INITIAL_STATE, advance, apply, choreographDetailed, pointBodies } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/🟦️.ts";
type Timeline = ReturnType<typeof choreographDetailed>["timeline"];
type State = Parameters<typeof choreographDetailed>[0];
type Choice = Extract<Parameters<typeof apply>[1], { type: "PlayRally" }>["choices"];
type Row = { id: string; phase: "rally" | "transition"; clearance: number; time: number; actors: readonly string[]; clips: readonly string[] };
type KinematicPeak = { value: number; id: string; actor: string; time: number };
const peaks: Record<"speed" | "acceleration", KinematicPeak> = {
  speed: { value: 0, id: "", actor: "", time: 0 },
  acceleration: { value: 0, id: "", actor: "", time: 0 },
};

/** 🏃️ Captures the peak floor speed and acceleration from the sampled world tracks. */
function trackKinematics(id: string, player: Timeline["players"][number]): void {
  const velocity = new Vector2(), prior = new Vector2();
  let priorDt = 0;
  for (let i = 1; i < player.keys.length; i++) {
    const a = player.keys[i - 1]!, b = player.keys[i]!, dt = b.timeS - a.timeS;
    if (dt <= 1e-6) continue;
    velocity.set((b.position.x - a.position.x) / dt, (b.position.z - a.position.z) / dt);
    const speed = velocity.length(), span = (dt + priorDt) / 2;
    if (speed > peaks.speed.value) peaks.speed = { value: speed, id, actor: player.id, time: b.timeS };
    if (priorDt > 0 && span > 1e-3) {
      const acceleration = velocity.distanceTo(prior) / span;
      if (acceleration > peaks.acceleration.value) peaks.acceleration = { value: acceleration, id, actor: player.id, time: a.timeS };
    }
    prior.copy(velocity);
    priorDt = dt;
  }
}

/** 📏️ Closest approach through a frame interval using the renderer's linear root interpolation. */
function approach(a0: Timeline["players"][number]["keys"][number], a1: typeof a0, b0: typeof a0, b1: typeof a0): readonly [number, number] {
  const delta = new Vector2(a0.position.x - b0.position.x, a0.position.z - b0.position.z);
  const velocity = new Vector2(a1.position.x - b1.position.x, a1.position.z - b1.position.z).sub(delta);
  const speed2 = velocity.lengthSq();
  const fraction = speed2 === 0 ? 0 : Math.max(0, Math.min(1, -delta.dot(velocity) / speed2));
  return [delta.addScaledVector(velocity, fraction).length(), a0.timeS + fraction * (a1.timeS - a0.timeS)];
}

/** 🥅️ Audits all rendered actors, including bench exchanges and switches between the court ends. */
function examine(id: string, state: State, choices: Choice, seed: number): Row[] {
  const { events } = apply(state, { type: "PlayRally", choices });
  const started = events.find((event) => event.type === "RallyStarted");
  if (started === undefined || started.type !== "RallyStarted") throw Error(id + " did not start");
  const plan = started.payload.plan;
  if (focus === id && process.env.VOLLEYBALL_AUDIT_PLAN === "1") {
    console.log(JSON.stringify({ plan: id, choices, steps: plan.steps, blocks: plan.blocks, attempts: plan.attempts }));
  }
  const { timeline } = choreographDetailed(state, plan, seed);
  const minima: Row[] = [];
  for (let i = 0; i < timeline.players.length; i++) {
    const a = timeline.players[i]!;
    trackKinematics(id, a);
    for (const b of timeline.players.slice(i + 1)) {
      const byPhase: Partial<Record<Row["phase"], Row>> = {};
      if (a.keys.length !== b.keys.length) throw Error(id + " has mismatched frames");
      for (let k = 0; k + 1 < a.keys.length; k++) {
        const [clearance, time] = approach(a.keys[k]!, a.keys[k + 1]!, b.keys[k]!, b.keys[k + 1]!);
        const phase = time <= plan.landing.t ? "rally" : "transition";
        if (clearance < (byPhase[phase]?.clearance ?? Infinity)) {
          const frame = time === a.keys[k + 1]!.timeS ? k + 1 : k;
          byPhase[phase] = { id, phase, clearance, time, actors: [a.id, b.id], clips: [a.keys[frame]!.clip, b.keys[frame]!.clip] };
        }
      }
      minima.push(...Object.values(byPhase));
    }
  }
  return minima;
}

const outcomes = ["kill", "ace", "blocked", "dug", "error", "serve-error"] as const;
const sets = ["outside", "quick", "opposite", "pipe", "back-row"] as const;
const receptions = ["perfect", "good", "poor"] as const;
const rows: Row[] = [];
let cases = 0;
const focus = process.argv[2];
const allOpponents = process.env.VOLLEYBALL_AUDIT_OPPONENTS === "all";
for (const discipline of ["indoor", "beach"] as const) {
  const serves = discipline === "indoor" ? ["serve-float", "serve-topspin", "serve-jump-topspin", "serve-jump-float"] as const : ["serve-float", "serve-sky-ball", "serve-topspin"] as const;
  const rotations = discipline === "indoor" ? [1, 2, 3, 4, 5, 6] as const : [1, 2] as const;
  for (const netHeight of ["men", "women"] as const) {
    for (const startRotation of rotations) for (const opponentRotation of allOpponents ? rotations : [undefined]) {
      for (const serving of ["us", "them"] as const) {
        const base = apply(INITIAL_STATE, { type: "StartMatch", discipline, netHeight, system: discipline === "indoor" ? "5-1" : "beach-2", ourRole: discipline === "indoor" ? "S" : "P1", startRotation, ...(opponentRotation === undefined ? {} : { opponentRotation }), serving, seed: 104 + startRotation }).state;
        const states = [{ state: base, name: "open" }];
        if (discipline === "beach") {
          let late = base;
          for (let i = 0; i < 6; i++) late = advance(late, pointBodies(late, i % 2 ? "away" : "home", i + 1));
          states.push({ state: late, name: "switch" });
        }
        for (const { state, name } of states) {
          const server = state.serving === "home" ? "us" : "them";
          const receiver = server === "us" ? "them" : "us";
          for (const [j, attackOutcome] of outcomes.entries()) {
            const id = [discipline, netHeight, startRotation, serving, name, attackOutcome].join("/") + (opponentRotation === undefined ? "" : `/opponent-${opponentRotation}`);
            if (focus !== undefined && !id.includes(focus)) continue;
            const winner = attackOutcome === "kill" || attackOutcome === "serve-error" ? receiver : server;
            const choices: Choice = { attackOutcome, winner, serveTechnique: serves[(startRotation + j) % serves.length]!, receptionQuality: receptions[(startRotation + j) % receptions.length]!, setChoice: sets[(startRotation + j) % sets.length]! };
            rows.push(...examine(id, state, choices, 81 + startRotation));
            cases++;
          }
        }
      }
    }
  }
}

for (const phase of ["rally", "transition"] as const) {
  const result = rows.filter((row) => row.phase === phase).sort((a, b) => a.clearance - b.clearance);
  console.log(JSON.stringify({ cases, phase, below: [0.2, 0.45, 0.5, 0.6, 0.75].map((threshold) => [threshold, new Set(result.filter((row) => row.clearance < threshold).map((row) => row.id)).size]), worst: result.slice(0, 7) }, null, 2));
}
console.log(JSON.stringify({ cases, kinematics: peaks }, null, 2));
