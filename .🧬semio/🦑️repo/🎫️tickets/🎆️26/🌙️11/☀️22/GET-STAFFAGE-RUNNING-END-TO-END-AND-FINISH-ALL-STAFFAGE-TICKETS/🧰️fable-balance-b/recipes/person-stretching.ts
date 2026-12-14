/** 🤸️ `stretch-routine` of the person stretching: every held pose was left and reached at speed (a `linear` hold next to a `smooth` way, whose tangent runs through the hold), a step of speed at 0.15, 6.85, 13.15 and 18.85 s that the standing foot could not hold, smaller ones at the other holds. Each hold now has its pose stated once more 0.25 s beside it (after its end, before its beginning), so the way out starts and the way in ends at rest; the two keys that peel the right foot off the floor for the quadriceps stretch move to where a start from rest reaches them.
 * @see ../lab.ts — the bench */
import type { Bench } from "../lab.ts";

export default ({ clip, before }: Bench): void => {
  const [out, into, PEEL1, PEEL2] = [0.25, 0.25, 0.42, 0.56];
  const bones = (t: number) => before.keys.find((k: any) => k.t === t).bones;
  const k = (t: number, pose: string, ease = "smooth", b?: unknown) => ({ t: Number(t.toFixed(5)), pose, ease, ...(b ? { bones: b } : {}) });
  clip.keys = [
    k(0, "ready", "linear"), k(0.15, "ready"), k(0.15 + out, "ready"),
    k(0.15 + PEEL1, "ready", "smooth", bones(0.28182)), k(0.15 + PEEL2, "ready", "smooth", bones(0.41364)),
    k(1.6 - into, "quad-stretch"), k(1.6, "quad-stretch", "linear"), k(5.4, "quad-stretch"), k(5.4 + out, "quad-stretch"),
    k(6.85 - PEEL2, "quad-stretch", "smooth", bones(6.58636)), k(6.85 - PEEL1, "quad-stretch", "smooth", bones(6.71818)),
    k(6.85 - into, "ready"), k(6.85, "ready", "linear"), k(7, "ready"), k(7 + out, "ready"),
    k(8.6 - into, "side-bend"), k(8.6, "side-bend", "linear"), k(11.4, "side-bend"), k(11.4 + out, "side-bend"),
    k(13 - into, "ready"), k(13, "ready", "linear"), k(13.15, "ready"), k(13.15 + out, "ready"),
    k(13.875, "heel-step"),
    k(14.6 - into, "hamstring-stretch"), k(14.6, "hamstring-stretch", "linear"), k(17.4, "hamstring-stretch"), k(17.4 + out, "hamstring-stretch"),
    k(18.125, "heel-step"),
    k(18.85 - into, "ready"), k(18.85, "ready", "linear"), k(19, "ready"),
  ];
};
