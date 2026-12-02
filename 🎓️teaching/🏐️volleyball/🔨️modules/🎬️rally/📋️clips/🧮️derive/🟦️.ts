/** 🧮️ Derives the clip contract of a staffage player asset: every number the choreographer needs comes from the asset, evaluated by the staffage evaluation (`evaluate`), nothing is typed in.
 *
 * Rules, all on the asset's own data. Ball anchors are the anchors of kind `attachment`. The contact is the first clip event titled "Ball contact ..." that targets a ball anchor, the end of the contact the next "Ball leaves ..." event of that anchor, the release (a toss) the first "Ball leaves ..." event before the contact. The flight is the ballistic phase that holds the contact (take-off at its start, landing at its end). The contact point is the evaluated position of the contact anchor at the contact time. The court travel is the filtered horizontal displacement of the `pelvis` from its place at t = 0, the release path the evaluated position of the release anchor, both on the frame grid of the baked clip (`frames = ceil(durationS * hz) + 1`), rounded to 0.1 mm.
 * A looping clip with authored in-place velocity supplies the forward and lateral court speed of the player. Its stride length is the distance covered in one period.
 * Test and build time only: the runtime never imports this module (it reads the derived JSON through `../🟦️.ts`).
 *
 * @see ../../../../🧬️schema/🎞️clips/🟦️.ts — the contract types
 * @see ../../../../../🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts — `evaluate` */
import { courtTravel } from "../../../🧍️figures/🏃️travel/🟦️.ts";
import { evaluate } from "../../../../../🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import type { AnchorPoint, AnchorTrack, ClipContract, PathTrack } from "../../../../🧬️schema/🎞️clips/🟦️.ts";

interface AssetEvent { readonly kind: string; readonly t: number; readonly target?: string; readonly title: { readonly en: string } }
interface AssetClip { readonly id: string; readonly durationS: number; readonly loop: boolean; readonly inPlaceVelocity?: { readonly forwardMS: number; readonly leftMS: number }; readonly contacts: readonly { readonly anchor: string; readonly fromS: number; readonly toS: number }[]; readonly events: readonly AssetEvent[]; readonly phases: readonly { readonly fromS: number; readonly toS: number; readonly ballistic?: boolean }[] }
/** 🧍️ The part of a staffage asset the derivation reads. */
export interface PlayerAsset { readonly id: string; readonly anchors: readonly { readonly id: string; readonly kind: string }[]; readonly clips: readonly AssetClip[] }

const round = (x: number): number => Math.round(x * 1e4) / 1e4;
const TRAVEL_MIN_M = 0.001;
interface Sampled { readonly bones: { readonly pelvis: { readonly frame: { readonly o: { readonly x: number; readonly z: number } } } }; readonly anchors: Readonly<Record<string, { readonly at: { readonly x: number; readonly y: number }; readonly z: number }>> }

/** 🎞️ The contract of every clip of `asset` on the frame grid of `hz` samples per second. */
export const deriveClips = (asset: PlayerAsset, hz: number): Record<string, ClipContract> => {
  const ball = new Set(asset.anchors.filter((a) => a.kind === "attachment").map((a) => a.id));
  const out: Record<string, ClipContract> = {};
  for (const clip of asset.clips) {
    const at = (t: number): Sampled => evaluate(asset as never, { kind: "clip", clip: clip.id, timeS: Math.min(Math.max(t, 0), clip.durationS) } as never) as unknown as Sampled;
    const frames = Math.max(2, Math.ceil(clip.durationS * hz) + 1), step = clip.durationS / (frames - 1);
    const ballEvents = clip.events.filter((e) => e.target !== undefined && ball.has(e.target));
    const hit = ballEvents.find((e) => e.title.en.startsWith("Ball contact"));
    const leaves = ballEvents.filter((e) => e.title.en.startsWith("Ball leaves"));
    const base: { -readonly [K in keyof ClipContract]: ClipContract[K] } = { durationS: clip.durationS, loop: clip.loop };
    const pointOf = (s: Sampled, anchor: string): AnchorPoint => ({ forwardM: round(s.anchors[anchor]!.at.x), heightM: round(s.anchors[anchor]!.at.y), leftM: round(s.anchors[anchor]!.z) });
    if (hit) {
      base.contactS = hit.t;
      base.contactAnchor = hit.target!;
      base.contact = pointOf(at(hit.t), hit.target!);
      const end = leaves.find((e) => e.target === hit.target && e.t > hit.t);
      if (end) base.contactEndS = end.t;
      const release = leaves.find((e) => e.t < hit.t);
      if (release) {
        base.releaseS = release.t;
        base.releaseAnchor = release.target!;
        base.release = pointOf(at(release.t), release.target!);
        const forwardM: number[] = [], heightM: number[] = [], leftM: number[] = [];
        for (let i = 0; i < frames; i++) {
          const p = pointOf(at(i * step), release.target!);
          forwardM.push(p.forwardM); heightM.push(p.heightM); leftM.push(p.leftM);
          if (i * step >= release.t) break;
        }
        base.hold = { forwardM, heightM, leftM } satisfies AnchorTrack;
      }
      const flight = clip.phases.find((p) => p.ballistic === true && p.fromS <= hit.t + 1e-9 && hit.t <= p.toS + 1e-9);
      if (flight) {
        base.takeoffS = flight.fromS;
        base.landingS = flight.toS;
      }
    }
    if (!clip.loop) {
      const p0 = at(0).bones.pelvis.frame.o;
      const forwardM: number[] = [], leftM: number[] = [];
      for (let i = 0; i < frames; i++) {
        const o = at(i * step).bones.pelvis.frame.o;
        forwardM.push(o.x - p0.x);
        leftM.push(o.z - p0.z);
      }
      if (Math.max(...forwardM.map(Math.abs), ...leftM.map(Math.abs)) > TRAVEL_MIN_M) base.travel = { forwardM: Array.from(courtTravel(forwardM, step), round), leftM: Array.from(courtTravel(leftM, step), round) } satisfies PathTrack;
    }
    if (clip.loop && clip.inPlaceVelocity) {
      const { forwardMS, leftMS } = clip.inPlaceVelocity;
      const speedMS = round(Math.hypot(forwardMS, leftMS));
      base.gait = { forwardMS, leftMS, speedMS, strideM: round(speedMS * clip.durationS) };
    }
    out[clip.id] = base;
  }
  return out;
};
