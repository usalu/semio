import { INITIAL_STATE, advance, apply, choreographDetailed, pointBodies } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎬️rally/🟦️.ts";
import { sampleTimeline } from "../../../../../../../🎓️teaching/🏐️volleyball/🔨️modules/🎞️snapshot/🟦️.ts";
for (const netHeight of ["men", "women"] as const) {
  for (const serving of ["us", "them"] as const) {
    let state = apply(INITIAL_STATE, { type: "StartMatch", discipline: "beach", system: "beach-2", ourRole: "P1", startRotation: 1, serving, netHeight, seed: 105 }).state;
    for (let i = 0; i < 6; i++) state = advance(state, pointBodies(state, i % 2 ? "away" : "home", i + 1));
    const {events} = apply(state, {type:"PlayRally", choices:{attackOutcome:"dug", winner:state.serving === "home" ? "us" : "them", serveTechnique:"serve-sky-ball", receptionQuality:"good", setChoice:"back-row"}});
    const started = events.find(e => e.type === "RallyStarted")!;
    const {timeline} = choreographDetailed(state, started.payload.plan, 82);
    const pair = timeline.players.filter(p => p.id.endsWith("-p1"));
    const turn = Math.min(...pair.flatMap(p => p.keys.flatMap((k, i) => k.clip === "ready-stance" && p.keys[i-1]?.clip === "block-jump" ? [k.timeS] : [])));
    let closest = Infinity;
    for (let i = 0; i <= 200; i++) {
      const [a,b] = sampleTimeline(timeline, turn+i/1000).players.filter(p=>p.id.endsWith("-p1"));
      closest = Math.min(closest, Math.hypot(a.position.x-b.position.x, a.position.z-b.position.z));
    }
    console.log({netHeight, serving, turn, closest});
    if (closest <= 1.44) throw Error("Insufficient reach clearance while turning out of the block");
  }
}
