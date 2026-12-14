/** 🚶️ The heel-to-toe step both walking keyers of this folder share (the worker with the carton, the person beside the bicycle): the stance and swing of `gait.ts` (`footing`) solved onto a body posed by full offsets, so arms and whatever else the pose turns out of the plane stay as they are, and the contact spans, phases and events of one stride.
 * @see ./ik.ts — the placement
 * @see ../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts — `footing`, `Stride` */
import { footing, round, type At, type Stride } from "../../../☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️gaits/gait.ts";
import { fold, place, posed, type Offsets } from "./ik.ts";

/** 🦵️ The bones and contact anchors of one leg and the time its heel strikes; a foot without a toe joint rolls over its ball as one piece. */
export type WalkLeg = { readonly thigh: string; readonly shank: string; readonly foot: string; readonly toe?: string; readonly heel: string; readonly ball: string; readonly phaseS: number };

/** 🦶️ The flat foot of a leg: the vector from heel to ball in the frame of the foot and the world angle of the foot when both are on the ground. */
export function flatFoot(asset: any, leg: WalkLeg): { readonly heelToBall: At; readonly flatDeg: number } {
  const of = (id: string) => asset.anchors.find((a: any) => a.id === id);
  const heelToBall = { x: of(leg.ball).x - of(leg.heel).x, y: of(leg.ball).y - of(leg.heel).y };
  return { heelToBall, flatDeg: (-Math.atan2(heelToBall.y, heelToBall.x) * 180) / Math.PI };
}

/** 🦿️ The offsets with both legs placed at the time `timeS` of the stride: `toBody` carries a place of the walk (x along the walk from the first heel strike, y above the ground) into the frame of the root. */
export function placeLegs(asset: any, offsets: Offsets, legs: readonly WalkLeg[], stride: Stride, timeS: number, toBody: (at: At) => At): Offsets {
  let posedOffsets = offsets;
  for (const leg of legs) {
    const { heelToBall, flatDeg } = flatFoot(asset, leg);
    const foot = footing(stride, leg.phaseS, timeS, flatDeg, heelToBall);
    const target = toBody(foot.at);
    const anchor = foot.pivot === "heel" ? leg.heel : leg.ball;
    const start = { ...posedOffsets, ...(leg.toe === undefined ? {} : { [leg.toe]: { ...posedOffsets[leg.toe], angleDeg: round(foot.toeDeg) } }), [leg.shank]: { ...posedOffsets[leg.shank], angleDeg: Math.min(posedOffsets[leg.shank]!.angleDeg!, -5) } };
    if (process.env.DEBUG) {
      const body = posed(asset, start);
      console.log(timeS, anchor, "target", target.x.toFixed(4), target.y.toFixed(4), "foot", foot.footDeg.toFixed(2), "now", body.anchor(anchor).x.toFixed(4), body.anchor(anchor).y.toFixed(4), body.angleDeg(leg.foot).toFixed(2), [leg.thigh, leg.shank, leg.foot].map((bone) => start[bone]!.angleDeg).join(" "));
    }
    posedOffsets = place(asset, start, [leg.thigh, leg.shank, leg.foot], (body) => [body.anchor(anchor).x - target.x, body.anchor(anchor).y - target.y, (fold(body.angleDeg(leg.foot) - foot.footDeg) * Math.PI) / 900], `${anchor} at ${timeS}`);
    if (posedOffsets[leg.shank]!.angleDeg! > 0) throw new Error(`the knee of ${leg.shank} is overstretched at ${timeS}`);
  }
  return posedOffsets;
}

/** 👣️ The contact spans, phases and events of the stride that begins at `fromS`: heel and ball of a foot are in contact together only while it is flat (`ballOnS` to `heelOffS` after its heel strike). With `joined` the ball of the trailing foot of the first double support is one span with its stance in the stride before, so the engine crossfades the root from it to the new heel; the first stride of a clip has it as its own span from `fromS`. */
export function strideMarks(legs: readonly [WalkLeg, WalkLeg], stride: Stride, ballOnS: number, heelOffS: number, fromS: number, joined: boolean, last: boolean): { readonly contacts: any[]; readonly times: Record<string, number> } {
  const at = (s: number): number => round(fromS + s, 5);
  const half = stride.durationS / 2;
  const [lead, trail] = legs;
  const toeOffTrail = stride.toeOffS - half;
  const contacts = [
    { anchor: lead.heel, fromS: at(0), toS: at(heelOffS) },
    { anchor: lead.ball, fromS: at(ballOnS), toS: at(stride.toeOffS) },
    { anchor: trail.heel, fromS: at(half), toS: at(half + heelOffS) },
    { anchor: trail.ball, fromS: at(half + ballOnS), toS: last ? at(stride.durationS) : at(stride.durationS + toeOffTrail) },
    ...(joined ? [] : [{ anchor: trail.ball, fromS: at(0), toS: at(toeOffTrail) }]),
  ];
  return { contacts, times: { strike: at(0), trailOff: at(toeOffTrail), flat: at(ballOnS), heelOff: at(heelOffS), trailStrike: at(half), leadOff: at(stride.toeOffS), trailFlat: at(half + ballOnS), trailHeelOff: at(half + heelOffS), end: at(stride.durationS) } };
}
