import { INITIAL_STATE, apply, choreographDetailed } from "/Users/ueli/Documents/semio/🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/🟦️.ts";
const outcomes = ["kill", "blocked", "dug", "error", "ace", "serve-error"] as const;
const serves = ["serve-float", "serve-jump-float", "serve-topspin", "serve-jump-topspin", "serve-underhand"] as const;
const quality = ["perfect", "good", "poor"] as const;
const sets = ["outside", "quick", "opposite", "pipe", "back-row"] as const;
const beach = process.argv[2]!.startsWith("b");
const i = Number(process.argv[2]!.replace("b",""));
const bo = ["kill", "blocked", "dug", "error", "ace", "serve-error"] as const;
const rotation = ((i % 6) + 1) as never;
const serving: "us" | "them" = beach ? (i % 3 ? "us" : "them") : i % 2 ? "us" : "them";
const state = beach ? apply(INITIAL_STATE, { type: "StartMatch", discipline: "beach", system: "beach-2", ourRole: "P1", startRotation: ((i % 2) + 1) as never, opponentRotation: (((i + 1) % 2) + 1) as never, serving, seed: 300 + i } as never).state : apply(INITIAL_STATE, { type: "StartMatch", discipline: "indoor", system: "5-1", ourRole: "OH1", startRotation: rotation, opponentRotation: (((i * 5) % 6) + 1) as never, serving, seed: 100 + i } as never).state;
const o = outcomes[i % 6]!;
const sv = (state as any).serving as string;
const w = o === "ace" || o === "blocked" || o === "error" ? sv : o === "kill" || o === "serve-error" ? (sv === "home" ? "away" : "home") : (i % 4 < 2 ? "home" : "away");
const choices: any = { serveTechnique: beach ? (["serve-float", "serve-sky-ball", "serve-topspin"] as const)[i % 3] : serves[i % 5], receptionQuality: quality[i % 3], setChoice: sets[i % 5], attackOutcome: o, winner: w === "home" ? "us" : "them" };
const r = apply(state, { type: "PlayRally", choices } as never);
const plan = (r.events[0] as any).payload.plan;
const { timeline } = choreographDetailed(state, plan, i);
const id = process.argv[3]!;
const p = timeline.players.find((q) => q.id === id)!;
for (let k = 0; k + 1 < p.keys.length; k++) {
  const a = p.keys[k]!, b = p.keys[k + 1]!, dt = b.timeS - a.timeS;
  const v = Math.hypot(b.position.x - a.position.x, b.position.z - a.position.z) / dt;
  if (v > 5.5) console.log(a.timeS.toFixed(3), b.timeS.toFixed(3), v.toFixed(2), a.clip, b.clip, a.clipTimeS.toFixed(2));
}
console.log(plan.steps.map((s: any) => `${s.kind}:${s.team}-${s.role}@${s.t.toFixed(2)}`).join(" "));
const diag = choreographDetailed(state, plan, i).diagnostics;
console.log("late", JSON.stringify(Object.entries(diag.lateness).filter(([, v]) => (v as number) > 1e-6)));
let last = "";
for (const k of p.keys) { const tag = k.clip + (k.mirror ? "~" : ""); if (tag !== last) { console.log(k.timeS.toFixed(2), tag, k.clipTimeS.toFixed(2), k.position.x.toFixed(2), k.position.z.toFixed(2)); last = tag; } }
for (let k = 1; k + 1 < p.keys.length; k++) {
  const a = p.keys[k - 1]!, b = p.keys[k]!, c = p.keys[k + 1]!;
  const v1 = [(b.position.x - a.position.x) / (b.timeS - a.timeS), (b.position.z - a.position.z) / (b.timeS - a.timeS)], v2 = [(c.position.x - b.position.x) / (c.timeS - b.timeS), (c.position.z - b.position.z) / (c.timeS - b.timeS)];
  const acc = Math.hypot(v2[0]! - v1[0]!, v2[1]! - v1[1]!) / ((c.timeS - a.timeS) / 2);
  if (acc > 20) console.log("ACC", b.timeS.toFixed(3), acc.toFixed(1), b.clip, b.clipTimeS.toFixed(2), Math.hypot(...v1).toFixed(2), Math.hypot(...v2).toFixed(2));
}
