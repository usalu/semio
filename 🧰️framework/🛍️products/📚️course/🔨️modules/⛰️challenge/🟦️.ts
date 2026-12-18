/** ⛰️ The challenges of a run: one rule table, the points a score earns, when a value misses, the time a task allows, the instant a learner acted and the hints an easy run gives.
 *
 * Each challenge is the one before plus one step: easy shows the keys (the numbers a task turns on) and hints, medium
 * shows the keys, hard hides them so the learner guesses, expert also runs every task against a clock. A value misses
 * when it lies farther from the truth than the reach of its set: on a logarithmic scale a factor, {@link REACH_FACTOR}
 * or the square root of the presented true values' max/min ratio where that is less; on a linear scale a distance,
 * half their spread, both widened by a relative {@link REACH_SLACK} of 1e-9 so a decimal typed at exactly the reach
 * stays within. Only `/`, `*`, `+`, `sqrt`, `−`, `abs`, explicit min/max and comparisons are used, all exactly rounded,
 * so an exact ×1000 never misses and every twin agrees bit for bit. The same miss drives the hints (easy) and the scoring
 * of guesses (hard, expert). Everything here is pure, so the device's deputy and the proctor decide alike.
 *
 * @see ../../README.md — the challenges
 * @see ../📏️scoring/🟦️.ts — the scoring of guesses with misses
 * @see ./🦀️.rs — the Rust twin
 */
import type { Challenge, Scale, Score, TaskKind, Timestamp } from "../../🧬️schema/🟦️.ts";

/** 📋️ What a challenge asks: whether the keys show, whether far-off answers get hints, whether tasks run against a clock, and the points a perfect run earns. */
export type ChallengeRules = { readonly keys: boolean; readonly hints: boolean; readonly timed: boolean; readonly par: number };

/** 🗻️ The rules of every challenge. */
export const CHALLENGE_RULES: { readonly [C in Challenge]: ChallengeRules } = {
  easy: { keys: true, hints: true, timed: false, par: 100 },
  medium: { keys: true, hints: false, timed: false, par: 200 },
  hard: { keys: false, hints: false, timed: false, par: 300 },
  expert: { keys: false, hints: false, timed: true, par: 400 },
};

/** 📖️ The rules of `challenge`. */
export function challengeRules(challenge: Challenge): ChallengeRules {
  return CHALLENGE_RULES[challenge];
}

/** 🔢️ The rank of a challenge: 0 easy, 1 medium, 2 hard, 3 expert. */
export function challengeRank(challenge: Challenge): number {
  switch (challenge) {
    case "easy":
      return 0;
    case "medium":
      return 1;
    case "hard":
      return 2;
    case "expert":
      return 3;
  }
}

/** 🧗️ Whether `challenge` is at least as demanding as `least`. */
export function challengeMeets(challenge: Challenge, least: Challenge): boolean {
  return challengeRank(challenge) >= challengeRank(least);
}

/** 💰️ The points a score earns at a challenge: `score × par`. */
export function points(score: Score, challenge: Challenge): number {
  return score * challengeRules(challenge).par;
}

/** 🔭️ The cap of the reach on a logarithmic scale, a factor: the reach of values that do not spread, widened by {@link REACH_SLACK} before a value misses. */
export const REACH_FACTOR = 1000;

/** 📡️ The reach of a set of presented true values on their scale. Logarithmic: a factor, `sqrt(hi / lo)` capped at {@link REACH_FACTOR}, the cap itself when they do not spread. Linear: a distance, `(hi − lo) / 2`, unbounded when they do not spread. A value that compares to nothing (`NaN`) takes no part. */
export function reach(values: readonly number[], scale: Scale): number {
  let lowest = Infinity;
  let highest = -Infinity;
  for (const value of values) {
    if (value < lowest) lowest = value;
    if (value > highest) highest = value;
  }
  if (scale === "linear") return highest > lowest ? (highest - lowest) / 2 : Infinity;
  if (!(highest > lowest)) return REACH_FACTOR;
  const root = Math.sqrt(highest / lowest);
  return root < REACH_FACTOR ? root : REACH_FACTOR;
}

/** 🪶️ The relative slack a reach is widened by before a value misses: a value typed in decimal at exactly the reach (`0.018` against `18`) lies a hair beyond it in binary and still counts as within. */
export const REACH_SLACK = 1e-9;

/** 🎯️ Whether `value` lies farther from `truth` than `reach` widened by {@link REACH_SLACK}: by the ratio `max / min` on a logarithmic scale, by the distance on a linear one; an infinite reach never misses. */
export function misses(value: number, truth: number, scale: Scale, reach: number): boolean {
  const bound = reach * (1 + REACH_SLACK);
  if (scale === "linear") return Math.abs(value - truth) > bound;
  return (value > truth ? value / truth : truth / value) > bound;
}

/** ⏲️ The seconds a timed task allows: a base and a share per presented item (per item and dimension for a matching). */
export const TASK_SECONDS = { base: 30, classification: 8, sorting: 12, matching: 12 } as const;

/** ⏳️ The seconds a timed task of `kind` allows for `items` presented items (and `dimensions` of a matching). */
export function taskSeconds(kind: TaskKind, items: number, dimensions: number): number {
  return TASK_SECONDS.base + TASK_SECONDS[kind] * items * (kind === "matching" ? dimensions : 1);
}

/** 🛫️ How far, in milliseconds, a device's claim may run ahead of the decider's clock before it is lowered: five minutes, more than an honest device's clock drifts, too little to buy a task more time. */
export const CLOCK_LEAD = 300_000;

/** 🕰️ The instant a learner acted as a decider counts it: the device's `at`, lowered to {@link CLOCK_LEAD} past the decider's `now`, then raised to `floor` (the run's start, or the task's opening; 0 for a start). An honest device decides at its own clock, so the lead never lowers its claims and the deputy and the proctor decide alike. */
export function acted(at: Timestamp, floor: Timestamp, now: Timestamp): Timestamp {
  const lead = now + CLOCK_LEAD;
  const capped = at < lead ? at : lead;
  return capped > floor ? capped : floor;
}
