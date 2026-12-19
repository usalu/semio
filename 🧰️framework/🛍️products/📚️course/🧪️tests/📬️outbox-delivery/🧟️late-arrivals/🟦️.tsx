/** 🧟️ The late arrivals tests of the 📬️ answer outbox suite: a request the client gave up on may still reach a slow proctor after a newer answer did; the proctor orders the answers of a task by their instant and supersedes the older, so whatever the outbox does the last answer the proctor holds is the learner's last edit.
 *
 * @see ../../../🧫️fixtures/🧟️late-arrivals/🔣️.json — the scenarios, language-agnostic
 */
import { expect, it } from "vitest";
import { type Command } from "@semio-tech/course";
import { Outbox, ProctorUnavailable, localStore, memoryStorageOrigin, type CommandVerdict } from "@semio-tech/course-react";
import scenarios from "../../../🧫️fixtures/🧟️late-arrivals/🔣️.json";
import { RUN, answer } from "../🟢️harness/🟦️.tsx";

const BACKOFF = { minMs: 60, maxMs: 80 };

const valueOf = (command: Command): string => (command.type === "record-answer" && command.answer.kind === "sorting" ? command.answer.order[0]! : "");

/** 🧟️ Plays one scenario against an outbox and a proctor that applies every command id once and holds the answer of the latest instant (an older one that arrives later is acknowledged and changes nothing); `backoff` is how long the outbox waits between tries. */
async function play(steps: readonly string[], backoff = BACKOFF, awaiting = true): Promise<{ readonly arrivals: string[]; readonly held: string | undefined }> {
  const area = memoryStorageOrigin().tab();
  const applied = new Set<string>();
  const arrivals: string[] = [];
  const late: Command[] = [];
  const hung: (() => void)[] = [];
  let held: string | undefined;
  let heldAt = -1;
  let clock = 0;
  let next: "normal" | "times-out" | "hangs" = "normal";
  const arrive = (command: Command): void => {
    if (applied.has(command.id)) return;
    applied.add(command.id);
    if (command.type !== "record-answer" || command.at <= heldAt) return;
    heldAt = command.at;
    arrivals.push(valueOf(command));
    held = valueOf(command);
  };
  const open = (): Outbox =>
    new Outbox({
      store: localStore(area, "test"),
      timing: backoff,
      send: async (command, signal): Promise<CommandVerdict> => {
        const mode = next;
        next = "normal";
        if (mode === "times-out") {
          late.push(command);
          throw new ProctorUnavailable("the request timed out");
        }
        if (mode === "hangs") {
          late.push(command);
          return new Promise<CommandVerdict>((_, reject) => {
            signal.addEventListener("abort", () => reject(signal.reason), { once: true });
            hung.push(() => reject(new ProctorUnavailable("the request timed out")));
          });
        }
        arrive(command);
        return { kind: "accepted", events: [] };
      },
    });
  let outbox = open();
  outbox.start();
  for (const step of steps) {
    const [what, value] = step.split(" ") as [string, string | undefined];
    if (what === "enqueue") {
      const expecting = next !== "normal";
      outbox.enqueue({ ...answer("t1", [value!]), at: (clock += 1) });
      if (expecting && awaiting) await expect.poll(() => late.length > 0).toBe(true);
    }
    else if (what === "attempt-times-out") next = "times-out";
    else if (what === "attempt-hangs") next = "hangs";
    else if (what === "calm") next = "normal";
    else if (what === "tick") await new Promise((later) => setTimeout(later, 3));
    else if (what === "wait-backoff") await expect.poll(() => outbox.status().activity === "retrying" && outbox.status().failures > 0).toBe(true);
    else if (what === "reload") {
      outbox.stop();
      outbox = open();
      outbox.start();
    } else if (what === "land") {
      for (const command of late.splice(0)) arrive(command);
      for (const giveUp of hung.splice(0)) giveUp();
    }
    else if (what === "drain") await outbox.settled(RUN);
    if (what === "wait-backoff") await new Promise((later) => setTimeout(later, 5));
  }
  outbox.stop();
  return { arrivals, held };
}

/** 🎲️ A seeded generator (mulberry32), so a failing sequence can be replayed. */
function seeded(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let mixed = Math.imul(state ^ (state >>> 15), state | 1);
    mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61);
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296;
  };
}

/** 🔷 Registers the late arrivals tests of the 📬️ answer outbox suite. */
export function registerLateArrivalsTests(): void {
  it("leaves the proctor holding the learner's last edit under any seeded mix of lost, late and hanging attempts, reloads and edits", { timeout: 60_000 }, async () => {
    for (let seed = 1; seed <= 150; seed++) {
      const random = seeded(seed);
      const steps: string[] = [];
      let last = "";
      for (let step = 0; step < 14; step++) {
        const roll = random();
        if (roll < 0.25) steps.push(random() < 0.75 ? "attempt-times-out" : "attempt-hangs");
        else if (roll < 0.7) steps.push(`enqueue v${(last = `${seed}-${step}`)}`);
        else if (roll < 0.8) steps.push("land");
        else if (roll < 0.88) steps.push("reload");
        else steps.push("tick");
      }
      steps.push("calm", "land", "drain", "land");
      if (last === "") continue;
      const { held } = await play(steps, { minMs: 1, maxMs: 3 }, false);
      expect(held, `seed ${seed}: ${steps.join(", ")}`).toBe(`v${last}`);
    }
  });

  for (const scenario of scenarios.scenarios) {
    it(`leaves the proctor holding the last edit: ${scenario.name}`, async () => {
      const { arrivals, held } = await play(scenario.steps);
      expect(arrivals).toEqual(scenario.arrivals);
      expect(held).toBe(scenario.held);
    });
  }
}
