/** 🧱️ `push-off` of the leaning person: the body moves towards the wall while the feet come under it and away from it afterwards, and the two ways met at speed when the back leaves the wall (1.4 s): a step of 0.1 m/s that the feet could not hold once the wall reaction was gone; the keys 5 and 10 ms beside the pose changes and the lifts of the feet (1.405, 1.46, 2.395 s) made further ones. The same keys now turn at rest: the keys of the way in (0.8 to 1.4 s) move onto a clock that keeps its speed at 0.8 s and stops at 1.4 s, those of the way out (1.4 to 1.98 s) onto one that starts at rest and has the old speed at 1.98 s (`3s² − 3s³ + s⁴`), every key with the pose it had; the left foot therefore lifts at 1.508 s instead of 1.45 s. The three keys beside are gone.
 * @see ../lab.ts — the bench */
import type { Bench } from "../lab.ts";

const [IN, TURN, OUT] = [0.8, 1.4, 1.98];
const rise = (s: number): number => 3 * s * s - 3 * s ** 3 + s ** 4;
const clock = (t: number): number => (t <= IN || t >= OUT ? t : t < TURN ? TURN - (TURN - IN) * rise((TURN - t) / (TURN - IN)) : TURN + (OUT - TURN) * rise((t - TURN) / (OUT - TURN)));

export default ({ clip, round }: Bench): void => {
  const moved = (then: number): number => {
    if (then <= IN || then >= OUT || then === TURN) return then;
    let [low, high] = then < TURN ? [IN, TURN] : [TURN, OUT];
    for (let i = 0; i < 60; i++) {
      const mid = (low + high) / 2;
      if (clock(mid) < then) low = mid;
      else high = mid;
    }
    return round(low, 3);
  };
  clip.keys = clip.keys.filter((k: any) => ![1.405, 1.46, 2.395].includes(k.t)).map((k: any) => ({ ...k, t: moved(k.t) }));
  for (const span of clip.contacts) [span.fromS, span.toS] = [moved(span.fromS), moved(span.toS)];
  for (const event of clip.events) event.t = moved(event.t);
};
