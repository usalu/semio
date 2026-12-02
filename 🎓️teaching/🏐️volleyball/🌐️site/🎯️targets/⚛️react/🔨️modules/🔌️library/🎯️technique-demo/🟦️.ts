/** 🎯️ The demo of one technique: the players perform the catalog technique at the technique's court spot with the clip's contact on the beat, the ball is fed to the contact point and leaves it with the catalog's launch speed, angle and spin, flown by the ball module. The timeline loops on the technique page.
 *
 * Launch numbers are the midpoints of the catalog ranges (`nominalLaunch` of the rally module); the clip, its contact time, contact point, release hand and pelvis travel come from the clip contract the choreographer shares (derived from the staffage player asset), so the hand meets the ball when the ball is there. Everything is deterministic.
 *
 * Both indoor block clips use the same apex pose. Its calibrated ball-centre attachment is authored on the swing clip.
 *
 * @see ../../../../../../🗂️catalog/🎯️techniques/🔣️.json — the techniques
 * @see ../../../../../../🔨️modules/🎬️rally/📋️clips/🟦️.ts — the clip contract
 */
import { BALLS, createBall, createWake, simulate, solveLaunch } from "../../../../../../🔨️modules/🏐️ball/🟦️.ts";
import { blockSlots, contactAt, contractOf, courtFor, linesOf, holdAt, nominalLaunch, offsetOf, playedBy, playedS, positionAt, travelAt } from "../../../../../../🔨️modules/🎬️rally/🟦️.ts";
import type { BallKey, PlayerKey, PlayerTrack, Timeline, Vec3 } from "../../../../../../🧬️schema/🎬️timeline/🟦️.ts";
import type { Technique } from "../📚️catalogs/🟦️.ts";
import type { Discipline } from "../🟦️.ts";

const v3 = (x: number, y: number, z: number): Vec3 => ({ x, y, z });
const lead = 1.6;
const STEP = 1 / 30;

type Spot = { readonly at: { readonly x: number; readonly z: number }; readonly feed: Vec3 | null; readonly toward: { readonly x: number; readonly z: number }; readonly role: string; readonly block?: { readonly gap: number; readonly gait: string } };

const spotOf = ({ id, family }: Technique, discipline: Discipline): Spot => {
  const base = discipline === "beach" ? 7.4 : 8.6;
  const beach = discipline === "beach";
  if (id === "set-hand-quick" || id === "set-hand-high-outside") {
    const pin = beach ? -3.5 : -4;
    return { at: { x: -1.6, z: id === "set-hand-quick" ? 1.9 : 3.2 }, feed: v3(-5.2, 0.8, 0), toward: { x: -0.75, z: id === "set-hand-quick" ? 0 : pin }, role: beach ? "p2" : "s" };
  }
  if (id === "attack-spike-line" || id === "attack-spike-cross") {
    return { at: { x: beach ? -0.25 : -0.9, z: -3.4 }, feed: v3(-1.6, 2.2, 1.6), toward: { x: 6, z: id === "attack-spike-line" ? -3.4 : 3.2 }, role: beach ? "p1" : "oh1" };
  }
  switch (family) {
    case "serve": return { at: { x: beach ? -8.65 : -9.65, z: 1.2 }, feed: null, toward: { x: 1, z: -0.1 }, role: beach ? "p1" : "oh1" };
    case "pass": return { at: { x: -5.2, z: 0 }, feed: v3(base, 2.6, -1.5), toward: { x: -1, z: 1.4 }, role: beach ? "p1" : "l" };
    case "set": return { at: { x: -1.6, z: 1.6 }, feed: v3(-5.2, 0.8, 0), toward: { x: -0.6, z: -3.4 }, role: beach ? "p2" : "s" };
    case "attack": return { at: { x: -0.9, z: -3.4 }, feed: v3(-1.6, 2.2, 1.6), toward: { x: 5.5, z: 2.2 }, role: beach ? "p1" : "oh1" };
    case "block": {
      const pair = id.startsWith("block-double-");
      const [pin, middle] = blockSlots(-2.5, linesOf(discipline).halfWidth, pair ? 2 : 1);
      const contactX = id.endsWith("-swing") ? (beach ? -0.32 : -0.20) : -0.07;
      return { at: { x: contactX, z: pin! }, feed: v3(2.8, 3.2, pin!), toward: { x: 6.5, z: beach ? 2 : pin! }, role: pair ? "oh1" : beach ? "p2" : "mb1", block: { gap: (middle ?? pin!) - pin!, gait: id.endsWith("-read") ? "shuffle-left" : "crossover-left" } };
    }
    case "defense": return { at: { x: -5.6, z: 1.0 }, feed: v3(1.0, 3.2, -2.6), toward: { x: -1.2, z: 1.6 }, role: beach ? "p1" : "l" };
  }
};

/** 🧱️ The blocker closes laterally in two cycles of the discipline's gait before planting for the jump. */
function closingBlocker(pin: readonly PlayerKey[], block: NonNullable<Spot["block"]>, discipline: Discipline): PlayerKey[] {
  const jump = pin.slice(1).map(key => ({ ...key, position: { ...key.position, z: key.position.z + block.gap } }));
  const plant = jump[0]!;
  const gait = contractOf(discipline, block.gait);
  const closeS = 2 * gait.durationS;
  const start = { ...plant.position, z: plant.position.z + gait.gait!.leftMS * closeS };
  return [
    { ...pin[0]!, position: start },
    { timeS: plant.timeS - closeS, position: start, facingRad: 0, clip: plant.clip === "swing-block-jump" ? "swing-block-close" : block.gait, clipTimeS: 0 },
    ...jump,
  ];
}

/** 🎯️ The looping timeline of a technique in a discipline. */
export function techniqueTimeline(technique: Technique, discipline: Discipline): Timeline {
  const model = BALLS[discipline === "beach" ? "fivb-beach" : "fivb-indoor"]!;
  const env = { ball: model };
  const surface = discipline === "beach" ? "sand" : "floor";
  const spot = spotOf(technique, discipline);
  const played = playedBy(technique.id, discipline);
  const c = played.contract;
  const startS = spot.feed === null ? 0 : lead;
  const contactS = startS + c.contactS!;
  const facing0 = spot.block ? 0 : Math.atan2(spot.toward.z - spot.at.z, spot.toward.x - spot.at.x) + played.turnRad;
  const run = travelAt(c, c.takeoffS ?? c.contactS!).forwardM;
  const contactPose = spot.block && discipline === "indoor" ? contractOf("indoor", "swing-block-jump") : c;
  const court = technique.family === "attack" || spot.block ? courtFor(v3(spot.at.x, 0, spot.at.z), facing0, contactPose) : technique.family === "serve" ? v3(spot.at.x - Math.cos(facing0) * run, 0, spot.at.z - Math.sin(facing0) * run) : v3(spot.at.x, 0, spot.at.z);
  const contact = contactAt(court, facing0, contactPose);
  const length = Math.hypot(spot.toward.x - contact.x, spot.toward.z - contact.z) || 1;
  const dir = { x: (spot.toward.x - contact.x) / length, z: (spot.toward.z - contact.z) / length };
  const launch = nominalLaunch(technique.id);
  const speed = technique.id === "serve-underhand" && discipline === "indoor" ? (launch.speed + technique.launch.speed.max) / 2 : launch.speed;
  const elevation = spot.block && discipline === "beach" ? technique.launch.angle.max * Math.PI / 180 : launch.angleRad;
  const velocity = v3(dir.x * speed * Math.cos(elevation), speed * Math.sin(elevation), dir.z * speed * Math.cos(elevation));
  const spin = v3(launch.spinAxis.x * launch.spinRate, launch.spinAxis.y * launch.spinRate, launch.spinAxis.z * launch.spinRate);
  const quick = technique.id === "set-hand-quick";
  const set = quick || technique.id === "set-hand-high-outside"
    ? solveLaunch({ from: contact, to: v3(spot.toward.x, quick ? 3.25 : 3.1, spot.toward.z), spin, env, wake: createWake(11), ...(quick ? { flightTime: 0.39 } : { apexHeight: 5.7 }) })
    : undefined;
  const facing = facing0;
  const keys: BallKey[] = [];
  const flight = (timeS: number, from: Vec3, start: Vec3, spinVector: Vec3, durationS: number, bounce: boolean): number => {
    const trajectory = simulate(createBall(from, start, spinVector, createWake(11), 0), env, { duration: durationS, dt: 0.004, surface, maxBounces: bounce ? 2 : 0 });
    let next = 0;
    for (const sample of trajectory.samples) {
      if (sample.time + 1e-9 < next && !(set && timeS >= contactS && sample === trajectory.samples.at(-1))) continue;
      next = sample.time + STEP;
      keys.push({ timeS: timeS + sample.time, position: sample.position, velocity: sample.velocity, angularVelocity: sample.angularVelocity, visible: true });
    }
    return trajectory.samples[trajectory.samples.length - 1]?.time ?? 0;
  };
  if (spot.feed === null) {
    const releaseS = startS + c.releaseS!, from = c.release!;
    for (let t = 0; t < releaseS - 1e-9; t += STEP) keys.push({ timeS: t, position: holdAt(court, facing, c, Math.max(0, t - startS)), angularVelocity: v3(0, 0, 0), visible: true });
    const o = offsetOf(from.forwardM, from.leftM, facing, false), p0 = v3(court.x + o.x, from.heightM, court.z + o.z), T = contactS - releaseS;
    for (let u = 0; u < T - 1e-9; u += STEP) keys.push({ timeS: releaseS + u, position: v3(p0.x + ((contact.x - p0.x) / T) * u, p0.y + ((contact.y - p0.y + 4.905 * T * T) / T) * u - 4.905 * u * u, p0.z + ((contact.z - p0.z) / T) * u), velocity: v3((contact.x - p0.x) / T, (contact.y - p0.y + 4.905 * T * T) / T - 9.81 * u, (contact.z - p0.z) / T), angularVelocity: v3(0, 0, 0), visible: true });
  } else {
    const feedStart = spot.block ? contactS - 0.24 : 0.25;
    const feedS = spot.block ? contactS - feedStart : contactS - 0.1;
    const solved = solveLaunch({ from: spot.feed, to: contact, spin: v3(0.2, 0.1, 0.2), env, flightTime: feedS, wake: createWake(11) });
    keys.push({ timeS: 0, position: spot.feed, velocity: v3(0, 0, 0), angularVelocity: v3(0, 0, 0), visible: !spot.block });
    const duration = flight(feedStart, spot.feed, solved.velocity, v3(0.2, 0.1, 0.2), solved.flightTime, false);
    keys.push({ timeS: feedStart + duration, position: contact, velocity: v3(0, 0, 0), angularVelocity: spin, visible: true });
  }
  const arrival = keys[keys.length - 1]!.timeS;
  const meet = Math.max(arrival, contactS);
  const flightS = flight(meet, contact, set?.velocity ?? velocity, spin, set?.flightTime ?? 2.2, !set);
  const pancake = technique.id === "dig-pancake";
  const clipStart = startS + (meet - contactS), clipEnd = clipStart + (spot.feed === null || pancake ? c.durationS : playedS(c));
  const player: PlayerKey[] = spot.feed === null || pancake ? [] : [{ timeS: 0, position: court, facingRad: facing, clip: "ready-stance", clipTimeS: 0 }];
  for (let t = clipStart; t < clipEnd; t += STEP) player.push({ timeS: t, position: positionAt(court, facing, c, t - clipStart), facingRad: facing, clip: played.id, clipTimeS: t - clipStart, ...(t === clipStart && clipStart > 0 ? { blendS: 0.2 } : {}) });
  player.push({ timeS: clipEnd, position: positionAt(court, facing, c, clipEnd - clipStart), facingRad: facing, ...(pancake ? { clip: played.id, clipTimeS: c.durationS } : { clip: "ready-stance", clipTimeS: 0, blendS: 0.3 }) });
  const demo: PlayerTrack = { id: "home-demo", team: "home", role: spot.role, number: 1, keys: player };
  const players = [demo];
  if (spot.block) {
    const keys = closingBlocker(player, spot.block, discipline);
    if (spot.block.gap) players.push({ id: "home-middle", team: "home", role: "mb1", number: 2, keys });
    else players[0] = { ...demo, keys };
  }
  const durationS = Math.round((Math.max(meet + Math.max(flightS, 1.6) + 0.5, clipEnd + 0.4)) * 10) / 10;
  return {
    schema: "semio.volleyball.timeline/v1",
    discipline,
    durationS,
    players,
    ball: { keys: keys.sort((a, b) => a.timeS - b.timeS), radiusM: model.radiusM },
    markers: [{ id: "contact", kind: "target", position: v3(contact.x, 0, contact.z), labelKey: "marker.contact", fromS: 0 }],
    arrows: [{ id: "launch", kind: "ball", points: [v3(contact.x, 0, contact.z), v3(contact.x + dir.x * 3, 0, contact.z + dir.z * 3)], labelKey: "arrow.launch", fromS: 0 }],
    events: [{ timeS: meet, key: "caption.contact", args: { technique: technique.id } }],
  };
}
