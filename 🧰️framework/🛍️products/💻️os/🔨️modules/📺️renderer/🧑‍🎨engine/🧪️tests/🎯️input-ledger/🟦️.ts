/** 🎯️ The Input Causality Ledger as laws over the pure module alone — no React, no shell, no fixture; the
 * same separation `🔀️surface-switch` and `🎚️continuous-gesture-lane` keep for their own units.
 *
 * 🏁️ Ticket 26/09/16/INPUT-CAUSALITY-LEDGER, design §1/§2 A/E/D. Four laws, stated so they can fail:
 *   L1 admit or refuse, never drop — `issue` mints a monotonic `inputSeq`, `settle` closes an entry
 *      exactly once (first outcome wins), `settled()` answers immediately for a closed entry, later for
 *      an open one, and a typed `dispatch-failed` refusal for an entry the ledger never heard of — never
 *      `undefined`;
 *   L2 causal closure — `compareCausalV1` sorts a guest follow-up (`causedBy = N`) after input `N` itself
 *      and before every later root input, a total order stable under any shuffle of the same set;
 *   L3 versioned registers — `createVersionedRegisterV1` is a CAS cell: a stale `expectedGeneration` is
 *      refused and leaves the register untouched, `null` is the unconditional write, and
 *      `resolveUtilityActivationV1` is the toggle-off/toggle-on truth table the picker interceptor uses;
 *   L4 batched samples — `createGestureSampleLaneV1` never drops an offered sample, keeps at most one
 *      send in flight, and never lets a later gesture's `begin` overtake an earlier `end` nor an `end`
 *      overtake samples still owed ahead of it.
 * Refusal surfacing (design §G) rides along: every refusal reason has a retryability, a plain console
 * line, a notify decision (guest/tick never toast) and bilingual notice text, throttled per reason. */

import { describe, expect, it, vi } from "vitest";
import controlScope from "../🧫️fixtures/🪟️control-scope/🔣️.json";
import refusalTexts from "../🧫️fixtures/input-refusal-text.json";
import gestureBarrier from "../🧫️fixtures/gesture-key-barrier.json";
import { createSendLaneV1 } from "../../🧱️elements/🚦️input-order/🟦️.ts";
import { applySetActiveToolEffect, applySetActiveUtilityEffect } from "../../🧱️elements/🏛️ShellHost/⚡️host-effects/🎛️view-state-effects/🟦️.ts";
type UtilityEffectInput = Parameters<typeof applySetActiveUtilityEffect>[0];
type ToolEffectInput = Parameters<typeof applySetActiveToolEffect>[0];

import {
  causalOrderKeyV1,
  compareCausalV1,
  createGestureSampleLaneV1,
  registerGestureLaneV1,
  runAfterGestureLanesV1,
  createInputLedgerV1,
  createRefusalNoticeThrottleV1,
  createVersionedRegisterV1,
  expectedGenerationFromArgsV1,
  inputAppliedV1,
  inputDiagnosticV1,
  inputRefusalNoticeTextV1,
  inputRefusalNotifiesV1,
  inputRefusalTextV1,
  inputRefusedV1,
  inputSupersededV1,
  resolveUtilityActivationV1,
  INPUT_REFUSAL_LABELS_V1,
  INPUT_REFUSAL_NOTIFIED_V1,
  INPUT_REFUSAL_RETRYABLE_V1,
  createHubIdentitySettleV1,
  inputAwaitsHubIdentityV1,
  INPUT_IDENTITY_SETTLE_LABEL_V1,
  inputIdentitySettleNoticeTextV1,
  type GestureSendV1,
  type InputOutcomeV1,
  type InputProvenanceV1,
  type InputRefusalReasonV1,
} from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { toolClickInTurnV1 } from "../../🧱️elements/🏛️ShellHost/🎯️requested-utility/🙋️author-choice/🟦️.ts";
import identityGate from "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🔐️identity-gate.json";

const gestureRoot = {};

const REFUSAL_REASONS = Object.keys(INPUT_REFUSAL_RETRYABLE_V1) as InputRefusalReasonV1[];

//#region 📒️L1 ledger
describe("input ledger", () => {
  it("mints a monotonic inputSeq and defaults provenance to a user-origin, windowless, causeless input", () => {
    const ledger = createInputLedgerV1();
    const first = ledger.issue({ controllerId: "c", action: "a" });
    const second = ledger.issue({ controllerId: "c", action: "a" });
    expect(first.provenance).toEqual({ windowId: null, inputSeq: 1, causedBy: null, origin: "user" });
    expect(second.provenance.inputSeq).toBe(2);
  });

  it("preserves given provenance except inputSeq, which the ledger always mints fresh", () => {
    const ledger = createInputLedgerV1();
    const given: InputProvenanceV1 = { windowId: "w1", inputSeq: 9999, causedBy: 5, origin: "guest" };
    const entry = ledger.issue({ controllerId: "c", action: "a", provenance: given });
    expect(entry.provenance).toEqual({ windowId: "w1", inputSeq: 1, causedBy: 5, origin: "guest" });
  });

  it("falls back to caller-supplied defaults only where the descriptor carries no provenance field", () => {
    const ledger = createInputLedgerV1();
    const entry = ledger.issue({ controllerId: "c", action: "a" }, { windowId: "w9", origin: "tick", causedBy: 3 });
    expect(entry.provenance).toEqual({ windowId: "w9", inputSeq: 1, causedBy: 3, origin: "tick" });
  });

  it("settles an entry exactly once — a second settle is refused and the first outcome wins", () => {
    const ledger = createInputLedgerV1();
    const entry = ledger.issue({ controllerId: "c", action: "a" });
    const seq = entry.provenance.inputSeq;
    expect(ledger.settle(inputAppliedV1(seq))).toBe(true);
    expect(ledger.outcome(seq)).toEqual({ kind: "applied", inputSeq: seq });
    expect(ledger.settle(inputSupersededV1(seq, seq + 1))).toBe(false);
    expect(ledger.outcome(seq)).toEqual({ kind: "applied", inputSeq: seq });
  });

  it("settle() on an inputSeq the ledger never issued returns false without side effects", () => {
    const ledger = createInputLedgerV1();
    expect(ledger.settle(inputAppliedV1(4242))).toBe(false);
    expect(ledger.outcome(4242)).toBeNull();
  });

  it("settled() resolves immediately for a closed entry and only after settle() for an open one", async () => {
    const ledger = createInputLedgerV1();
    const closedEntry = ledger.issue({ controllerId: "c", action: "a" });
    const closedSeq = closedEntry.provenance.inputSeq;
    ledger.settle(inputAppliedV1(closedSeq));
    await expect(ledger.settled(closedSeq)).resolves.toEqual({ kind: "applied", inputSeq: closedSeq });

    const openEntry = ledger.issue({ controllerId: "c", action: "a" });
    const openSeq = openEntry.provenance.inputSeq;
    let resolved = false;
    const waiting = ledger.settled(openSeq).then((outcome) => {
      resolved = true;
      return outcome;
    });
    await Promise.resolve();
    await Promise.resolve();
    expect(resolved).toBe(false);
    ledger.settle(inputAppliedV1(openSeq));
    await expect(waiting).resolves.toEqual({ kind: "applied", inputSeq: openSeq });
    expect(resolved).toBe(true);
  });

  it("settled() on an unknown inputSeq resolves to a dispatch-failed refusal, never undefined", async () => {
    const ledger = createInputLedgerV1();
    await expect(ledger.settled(777)).resolves.toEqual({
      kind: "refused",
      inputSeq: 777,
      reason: "dispatch-failed",
      retryable: true,
      detail: "unknown input",
    });
  });

  it("caps concurrent settled() waiters — the waiter past waiterSlots resolves immediately as dispatch-failed", async () => {
    const ledger = createInputLedgerV1({ waiterSlots: 2 });
    const entry = ledger.issue({ controllerId: "c", action: "a" });
    const seq = entry.provenance.inputSeq;
    const first = ledger.settled(seq);
    const second = ledger.settled(seq);
    const third = ledger.settled(seq);
    await expect(third).resolves.toEqual({
      kind: "refused",
      inputSeq: seq,
      reason: "dispatch-failed",
      retryable: true,
      detail: "waiter slots exhausted",
    });
    ledger.settle(inputAppliedV1(seq));
    await expect(first).resolves.toEqual({ kind: "applied", inputSeq: seq });
    await expect(second).resolves.toEqual({ kind: "applied", inputSeq: seq });
  });

  it("census() counts issued, applied, superseded, refused-per-reason and pending", () => {
    const ledger = createInputLedgerV1();
    const a = ledger.issue({ controllerId: "c", action: "a" });
    const b = ledger.issue({ controllerId: "c", action: "a" });
    const c = ledger.issue({ controllerId: "c", action: "a" });
    ledger.issue({ controllerId: "c", action: "a" });
    ledger.settle(inputAppliedV1(a.provenance.inputSeq));
    ledger.settle(inputSupersededV1(b.provenance.inputSeq, c.provenance.inputSeq));
    ledger.settle(inputRefusedV1(c.provenance.inputSeq, "queue-full"));
    const census = ledger.census();
    expect(census.issued).toBe(4);
    expect(census.applied).toBe(1);
    expect(census.superseded).toBe(1);
    expect(census.refused["queue-full"]).toBe(1);
    expect(census.refused["stale-generation"]).toBe(0);
    expect(census.pending).toBe(1);
    expect(ledger.pending()).toBe(1);
  });

  it("forgets the oldest closed outcome once history exceeds historySlots", () => {
    const ledger = createInputLedgerV1({ historySlots: 2 });
    const seqs: number[] = [];
    for (let round = 0; round < 3; round += 1) {
      const entry = ledger.issue({ controllerId: "c", action: "a" });
      seqs.push(entry.provenance.inputSeq);
      ledger.settle(inputAppliedV1(entry.provenance.inputSeq));
    }
    expect(ledger.outcome(seqs[0])).toBeNull();
    expect(ledger.outcome(seqs[1])).not.toBeNull();
    expect(ledger.outcome(seqs[2])).not.toBeNull();
  });

  /** 🎬️ `recent()` is the shape a behavioural-parity probe reads on BOTH renderers (the wgpu target's own
   * `dumpChrome` action ledger is its twin): issue order, an open entry visible as itself, bounded by the
   * same history slots (ticket 26/09/17/WGPU-RENDERER-REACT-PARITY, packet W5b). */
  it("recent() answers the last entries in issue order, open ones included, bounded by historySlots", () => {
    const ledger = createInputLedgerV1({ historySlots: 3 });
    const first = ledger.issue({ controllerId: "c", action: "one", provenance: { windowId: "w1", origin: "user", causedBy: null } });
    ledger.settle(inputAppliedV1(first.provenance.inputSeq));
    const second = ledger.issue({ controllerId: "c", action: "two", provenance: { windowId: "w1", origin: "guest", causedBy: first.provenance.inputSeq } });
    ledger.settle(inputRefusedV1(second.provenance.inputSeq, "undeclared-action"));
    ledger.issue({ controllerId: "c", action: "three", provenance: { windowId: null, origin: "gesture", causedBy: null } });

    const rows = ledger.recent();
    expect(rows.map((row) => row.action)).toEqual(["one", "two", "three"]);
    expect(rows.map((row) => row.inputSeq)).toEqual([1, 2, 3]);
    expect(rows[0].outcome).toEqual(inputAppliedV1(1));
    expect(rows.map((row) => row.controllerId)).toEqual(["c", "c", "c"]);
    expect(rows[1].origin).toBe("guest");
    expect(rows[1].causedBy).toBe(1);
    expect(rows[2].outcome).toBeNull();
    expect(rows[2].windowId).toBeNull();
    expect(ledger.recent(2).map((row) => row.action)).toEqual(["two", "three"]);

    for (const action of ["four", "five", "six"]) {
      const later = ledger.issue({ controllerId: "c", action });
      ledger.settle(inputAppliedV1(later.provenance.inputSeq));
    }
    expect(ledger.entry(1)).toBeNull();
    expect(ledger.recent().map((row) => row.action)).toEqual(["four", "five", "six"]);
  });
});
//#endregion 📒️L1 ledger

//#region 🔗️L2 causal order
describe("causal order", () => {
  it("causalOrderKeyV1 is causedBy when present, else inputSeq", () => {
    expect(causalOrderKeyV1({ inputSeq: 5, causedBy: null })).toBe(5);
    expect(causalOrderKeyV1({ inputSeq: 5, causedBy: 2 })).toBe(2);
  });

  it("compareCausalV1 sorts a follow-up right after its cause and before any later root input", () => {
    const cause = { inputSeq: 10, causedBy: null };
    const followUp = { inputSeq: 15, causedBy: 10 };
    const laterRoot = { inputSeq: 11, causedBy: null };
    expect(compareCausalV1(cause, followUp)).toBeLessThan(0);
    expect(compareCausalV1(followUp, laterRoot)).toBeLessThan(0);
    expect([laterRoot, followUp, cause].sort(compareCausalV1).map((item) => item.inputSeq)).toEqual([10, 15, 11]);
  });

  it("sorts a shuffled array deterministically, every follow-up landing after its cause and before any later root (a few hundred random arrays)", () => {
    const rand = mulberry32(0x494e5055);
    for (let trial = 0; trial < 300; trial += 1) {
      const items = buildCausalItems(rand, 10 + (trial % 12));
      const canonical = [...items].sort(compareCausalV1).map((item) => item.inputSeq);
      for (let shuffle = 0; shuffle < 4; shuffle += 1) {
        const sorted = shuffleWith(items, rand).sort(compareCausalV1).map((item) => item.inputSeq);
        expect(sorted).toEqual(canonical);
      }
      const positionOf = new Map(canonical.map((seq, index) => [seq, index]));
      for (const item of items) {
        if (item.causedBy === null) continue;
        expect(positionOf.get(item.inputSeq)!).toBeGreaterThan(positionOf.get(item.causedBy)!);
        for (const other of items) {
          if (other.causedBy === null && other.inputSeq > item.causedBy) {
            expect(positionOf.get(item.inputSeq)!).toBeLessThan(positionOf.get(other.inputSeq)!);
          }
        }
      }
    }
  });
});

/** 🎲️ A tiny deterministic PRNG so the property test above is reproducible across runs. */
function mulberry32(seed: number): () => number {
  let state = seed | 0;
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** 🎲️ A random causal set: each input is a root, or (with roots already minted) a follow-up of a
 * randomly chosen earlier root — the shape `causedBy` is defined over in the design. */
function buildCausalItems(rand: () => number, count: number): { inputSeq: number; causedBy: number | null }[] {
  const roots: number[] = [];
  const items: { inputSeq: number; causedBy: number | null }[] = [];
  for (let seq = 1; seq <= count; seq += 1) {
    const causedBy = roots.length > 0 && rand() < 0.4 ? roots[Math.floor(rand() * roots.length)] : null;
    items.push({ inputSeq: seq, causedBy });
    if (causedBy === null) roots.push(seq);
  }
  return items;
}

function shuffleWith<T>(items: readonly T[], rand: () => number): T[] {
  const copy = items.slice();
  for (let index = copy.length - 1; index > 0; index -= 1) {
    const swapWith = Math.floor(rand() * (index + 1));
    [copy[index], copy[swapWith]] = [copy[swapWith], copy[index]];
  }
  return copy;
}
//#endregion 🔗️L2 causal order

//#region 🔢️L3 versioned register
describe("versioned register", () => {
  it("applies a write whose expectedGeneration matches, and bumps the generation", () => {
    const cell = createVersionedRegisterV1<string | null>(null);
    expect(cell.read()).toEqual({ value: null, generation: 0 });
    const result = cell.write("a", 0);
    expect(result).toEqual({ kind: "applied", register: { value: "a", generation: 1 }, changed: true });
    expect(cell.read()).toEqual({ value: "a", generation: 1 });
  });

  it("refuses a stale expectedGeneration with stale-generation and leaves the register untouched", () => {
    const cell = createVersionedRegisterV1("a");
    cell.write("b", 0);
    const before = cell.read();
    const result = cell.write("c", 0);
    expect(result).toEqual({ kind: "refused", reason: "stale-generation", register: before, expected: 0 });
    expect(cell.read()).toEqual(before);
  });

  it("treats a null expectedGeneration as the unconditional write", () => {
    const cell = createVersionedRegisterV1("a");
    cell.write("b", 0);
    const result = cell.write("z", null);
    expect(result.kind).toBe("applied");
    expect(cell.read()).toEqual({ value: "z", generation: 2 });
  });

  it("reports changed:false when the written value equals the current one under Object.is", () => {
    const cell = createVersionedRegisterV1("a");
    const result = cell.write("a", 0);
    expect(result).toEqual({ kind: "applied", register: { value: "a", generation: 0 }, changed: false });
  });

  it("respects a custom equals function instead of Object.is", () => {
    const cell = createVersionedRegisterV1({ id: 1 }, (a, b) => a.id === b.id);
    const result = cell.write({ id: 1 }, 0);
    expect(result.kind).toBe("applied");
    expect(result.kind === "applied" && result.changed).toBe(false);
  });

  it("resolveUtilityActivationV1 matches the truth table: empty request or re-request of the active one deactivates, else activates", () => {
    expect(resolveUtilityActivationV1(null, "")).toBeNull();
    expect(resolveUtilityActivationV1("x", "")).toBeNull();
    expect(resolveUtilityActivationV1("x", "x")).toBeNull();
    expect(resolveUtilityActivationV1(undefined, "x")).toBe("x");
    expect(resolveUtilityActivationV1(null, "y")).toBe("y");
    expect(resolveUtilityActivationV1("x", "y")).toBe("y");
  });

  it("expectedGenerationFromArgsV1 accepts only finite, non-negative, safe integers", () => {
    expect(expectedGenerationFromArgsV1({ expectedGeneration: 3 })).toBe(3);
    expect(expectedGenerationFromArgsV1({ expectedGeneration: 0 })).toBe(0);
    expect(expectedGenerationFromArgsV1({ expectedGeneration: -1 })).toBeNull();
    expect(expectedGenerationFromArgsV1({ expectedGeneration: 1.5 })).toBeNull();
    expect(expectedGenerationFromArgsV1({ expectedGeneration: Number.NaN })).toBeNull();
    expect(expectedGenerationFromArgsV1({ expectedGeneration: Number.POSITIVE_INFINITY })).toBeNull();
    expect(expectedGenerationFromArgsV1({ expectedGeneration: "3" })).toBeNull();
    expect(expectedGenerationFromArgsV1({})).toBeNull();
    expect(expectedGenerationFromArgsV1(null)).toBeNull();
    expect(expectedGenerationFromArgsV1(undefined)).toBeNull();
    expect(expectedGenerationFromArgsV1("not an object")).toBeNull();
  });
});
//#endregion 🔢️L3 versioned register

//#region 🔔️Refusal surfacing
describe("refusal surfacing", () => {
  it("inputRefusedV1 fills retryable from INPUT_REFUSAL_RETRYABLE_V1 for every reason", () => {
    for (const reason of REFUSAL_REASONS) {
      expect(inputRefusedV1(7, reason)).toEqual({ kind: "refused", inputSeq: 7, reason, retryable: INPUT_REFUSAL_RETRYABLE_V1[reason] });
    }
  });

  it("carries an exact typed native diagnostic without parsing its message", () => {
    const diagnostic = inputDiagnosticV1({ code: "stdio.snapshot-edit.invalid-source", message: "foreign prose", span: { line: 3, column: 3, length: 1 }, params: { path: "/rows/2/name", ignored: 4 } });
    expect(diagnostic).toEqual({ code: "stdio.snapshot-edit.invalid-source", message: "foreign prose", span: { line: 3, column: 3, length: 1 }, params: { path: "/rows/2/name" } });
    expect(inputRefusedV1(7, "dispatch-failed", "stdio.snapshot-edit.invalid-source", diagnostic)).toEqual({ kind: "refused", inputSeq: 7, reason: "dispatch-failed", retryable: true, detail: "stdio.snapshot-edit.invalid-source", diagnostic });
  });

  it("carries an optional detail without disturbing retryable", () => {
    expect(inputRefusedV1(7, "queue-full", "backlog")).toEqual({
      kind: "refused",
      inputSeq: 7,
      reason: "queue-full",
      retryable: true,
      detail: "backlog",
    });
  });

  it("inputRefusalTextV1 names the seq, action, reason, origin, window, cause and detail", () => {
    const provenance: InputProvenanceV1 = { windowId: "w7", inputSeq: 12, causedBy: 5, origin: "guest" };
    const outcome = inputRefusedV1(12, "stale-generation", "observed generation 2") as Extract<InputOutcomeV1, { kind: "refused" }>;
    const text = inputRefusalTextV1("setActiveUtility", outcome, provenance);
    for (const fragment of ["#12", "setActiveUtility", "stale-generation", "guest", "window=w7", "causedBy=#5", "observed generation 2"]) {
      expect(text).toContain(fragment);
    }
  });

  it.each(refusalTexts)("inputRefusalTextV1 tail: $name", (row) => {
    const outcome = inputRefusedV1(1, "dispatch-failed", row.detail, row.diagnostic) as Extract<InputOutcomeV1, { kind: "refused" }>;
    const text = inputRefusalTextV1("setCamera", outcome, { windowId: null, inputSeq: 1, causedBy: null, origin: "tick" });
    expect(text).toBe(["input #1 setCamera refused: dispatch-failed (tick)", row.tail].join(""));
  });

  it("never notifies a guest- or tick-origin refusal, whatever the reason", () => {
    for (const origin of ["guest", "tick"] as const) {
      for (const reason of REFUSAL_REASONS) {
        const outcome = inputRefusedV1(1, reason) as Extract<InputOutcomeV1, { kind: "refused" }>;
        const provenance: InputProvenanceV1 = { windowId: null, inputSeq: 1, causedBy: null, origin };
        expect(inputRefusalNotifiesV1(outcome, provenance)).toBe(false);
      }
    }
  });
  it("never notifies a gesture-origin refusal (a scene host's pointer/camera stream is its own feedback), whatever the reason", () => {
    const provenance = { windowId: "w", inputSeq: 9, causedBy: null, origin: "gesture" as const };
    for (const reason of Object.keys(INPUT_REFUSAL_NOTIFIED_V1) as InputRefusalReasonV1[]) {
      expect(inputRefusalNotifiesV1(inputRefusedV1(9, reason) as Extract<InputOutcomeV1, { kind: "refused" }>, provenance)).toBe(false);
    }
    expect(inputRefusalNotifiesV1(inputRefusedV1(9, "dispatch-failed") as Extract<InputOutcomeV1, { kind: "refused" }>, { ...provenance, origin: "user" })).toBe(true);
  });

  it("follows INPUT_REFUSAL_NOTIFIED_V1 for a user-origin refusal", () => {
    for (const reason of REFUSAL_REASONS) {
      const outcome = inputRefusedV1(1, reason) as Extract<InputOutcomeV1, { kind: "refused" }>;
      const provenance: InputProvenanceV1 = { windowId: null, inputSeq: 1, causedBy: null, origin: "user" };
      expect(inputRefusalNotifiesV1(outcome, provenance)).toBe(INPUT_REFUSAL_NOTIFIED_V1[reason]);
    }
  });

  it("inputRefusalNoticeTextV1 answers each language for its own tag and joins every language for an unknown tag, for every reason", () => {
    for (const reason of Object.keys(INPUT_REFUSAL_LABELS_V1) as InputRefusalReasonV1[]) {
      const label = INPUT_REFUSAL_LABELS_V1[reason];
      expect(inputRefusalNoticeTextV1(reason, "de")).toBe(label.de);
      expect(inputRefusalNoticeTextV1(reason, "en")).toBe(label.en);
      expect(inputRefusalNoticeTextV1(reason, "DE")).toBe(label.de);
      expect(inputRefusalNoticeTextV1(reason, "de-DE")).toBe(label.de);
      for (const locale of ["fr", "", "fr-CA"]) {
        expect(inputRefusalNoticeTextV1(reason, locale)).toBe(`${label.en} | ${label.de}`);
      }
    }
  });

  it("inputIdentitySettleNoticeTextV1 answers each language for its own tag and joins every language for an unknown tag", () => {
    expect(inputIdentitySettleNoticeTextV1("de")).toBe(INPUT_IDENTITY_SETTLE_LABEL_V1.de);
    expect(inputIdentitySettleNoticeTextV1("en")).toBe(INPUT_IDENTITY_SETTLE_LABEL_V1.en);
    expect(inputIdentitySettleNoticeTextV1("fr")).toBe(`${INPUT_IDENTITY_SETTLE_LABEL_V1.en} | ${INPUT_IDENTITY_SETTLE_LABEL_V1.de}`);
  });

  it("gives every refusal reason a non-empty English and German label", () => {
    for (const reason of REFUSAL_REASONS) {
      expect(INPUT_REFUSAL_LABELS_V1[reason].en.length).toBeGreaterThan(0);
      expect(INPUT_REFUSAL_LABELS_V1[reason].de.length).toBeGreaterThan(0);
    }
  });

  it("createRefusalNoticeThrottleV1 admits once per window per reason, independently per reason", () => {
    const throttle = createRefusalNoticeThrottleV1(1000);
    expect(throttle.admit("queue-full", 0)).toBe(true);
    expect(throttle.admit("queue-full", 500)).toBe(false);
    expect(throttle.admit("queue-full", 999)).toBe(false);
    expect(throttle.admit("queue-full", 1000)).toBe(true);
    expect(throttle.admit("stale-generation", 500)).toBe(true);
  });
});
//#endregion 🔔️Refusal surfacing

//#region 🖱️L4 gesture sample lane
/** 🔌️ A receiver whose round trips are resolved by the test one at a time — copied from
 * `🎚️continuous-gesture-lane`'s `manualReceiver`, adapted to the lane's discriminated send item. */
function manualLaneReceiver<Sample, Extra>() {
  const sent: GestureSendV1<Sample, Extra>[] = [];
  const pending: { resolve: () => void; reject: (error: unknown) => void }[] = [];
  return {
    sent,
    pending,
    send(item: GestureSendV1<Sample, Extra>) {
      sent.push(item);
      return new Promise<void>((resolve, reject) => pending.push({ resolve, reject }));
    },
    async settleOne() {
      const next = pending.shift();
      next?.resolve();
      await Promise.resolve();
      await Promise.resolve();
    },
    async failOne(error: unknown) {
      const next = pending.shift();
      next?.reject(error);
      await Promise.resolve();
      await Promise.resolve();
    },
    async drain() {
      while (pending.length > 0) {
        const next = pending.shift();
        next?.resolve();
        await Promise.resolve();
        await Promise.resolve();
      }
    },
  };
}

describe("gesture sample lane", () => {
  it("runs a discrete task (a double-click) only after every owed press and release, never beside the one in flight", async () => {
    const events: string[] = [];
    const releases: Array<() => void> = [];
    const lane = createGestureSampleLaneV1<number, void>({
      send: item => { events.push(`send:${item.phase}`); return new Promise<void>(resolve => { releases.push(resolve); }); },
    });
    lane.begin(1, 10, undefined);
    lane.end(10, undefined);
    lane.after(() => { events.push("task"); });
    expect(events).toEqual(["send:begin"]);
    releases.shift()!();
    await Promise.resolve(); await Promise.resolve();
    expect(events).toEqual(["send:begin", "send:end"]);
    releases.shift()!();
    await Promise.resolve(); await Promise.resolve();
    expect(events).toEqual(["send:begin", "send:end", "task"]);
  });

  it("merges every offer made while a send is in flight into exactly one live send, samples in order", async () => {
    const receiver = manualLaneReceiver<number, void>();
    const lane = createGestureSampleLaneV1<number, void>({ send: receiver.send.bind(receiver) });
    lane.offer(1);
    for (let sample = 2; sample <= 10; sample += 1) lane.offer(sample);
    expect(receiver.sent).toEqual([{ phase: "live", gestureId: null, samples: [1] }]);
    expect(lane.owed()).toBe(9);
    await receiver.settleOne();
    expect(receiver.sent).toEqual([
      { phase: "live", gestureId: null, samples: [1] },
      { phase: "live", gestureId: null, samples: [2, 3, 4, 5, 6, 7, 8, 9, 10] },
    ]);
  });

  it("never lets a later gesture's begin overtake a previous end, nor an end overtake samples owed ahead of it", async () => {
    const receiver = manualLaneReceiver<number, undefined>();
    const lane = createGestureSampleLaneV1<number, undefined>({ send: receiver.send.bind(receiver) });
    lane.begin(1, 0, undefined);
    for (let sample = 1; sample <= 5; sample += 1) lane.offer(sample);
    lane.end(6, undefined);
    lane.begin(2, 0, undefined);
    for (let sample = 7; sample <= 9; sample += 1) lane.offer(sample);
    lane.end(10, undefined);

    await receiver.drain();
    expect(receiver.sent.map((item) => item.phase)).toEqual(["begin", "live", "end", "begin", "live", "end"]);
    expect(receiver.sent[1]).toEqual({ phase: "live", gestureId: 1, samples: [1, 2, 3, 4, 5] });
    expect(receiver.sent[4]).toEqual({ phase: "live", gestureId: 2, samples: [7, 8, 9] });
  });

  it("frees the lane and still sends what is owed when a send rejects, calling onFault", async () => {
    const receiver = manualLaneReceiver<number, void>();
    const faults: unknown[] = [];
    const lane = createGestureSampleLaneV1<number, void>({ send: receiver.send.bind(receiver), onFault: (error) => faults.push(error) });
    lane.offer(1);
    lane.offer(2);
    await receiver.failOne(new Error("refused"));
    expect(faults).toHaveLength(1);
    expect(receiver.sent.map((item) => item.phase)).toEqual(["live", "live"]);
    expect(receiver.sent[1]).toEqual({ phase: "live", gestureId: null, samples: [2] });
    await receiver.drain();
    expect(lane.inFlight()).toBe(false);
  });

  it("splits a batch across maxBatch into two live sends, dropping nothing", async () => {
    const receiver = manualLaneReceiver<number, void>();
    const lane = createGestureSampleLaneV1<number, void>({ send: receiver.send.bind(receiver), maxBatch: 3 });
    lane.offer(1);
    for (let sample = 2; sample <= 7; sample += 1) lane.offer(sample);
    expect(lane.owed()).toBe(6);
    await receiver.drain();
    const liveSamples = receiver.sent.filter((item) => item.phase === "live").map((item) => (item as Extract<typeof item, { phase: "live" }>).samples);
    expect(liveSamples).toEqual([[1], [2, 3, 4], [5, 6, 7]]);
  });

  it("drains immediately for a synchronous, void-returning send", () => {
    const sent: GestureSendV1<number, void>[] = [];
    const lane = createGestureSampleLaneV1<number, void>({
      send: (item) => {
        sent.push(item);
      },
    });
    lane.offer(1);
    lane.offer(2);
    lane.offer(3);
    expect(sent).toEqual([
      { phase: "live", gestureId: null, samples: [1] },
      { phase: "live", gestureId: null, samples: [2] },
      { phase: "live", gestureId: null, samples: [3] },
    ]);
    expect(lane.inFlight()).toBe(false);
    expect(lane.sent()).toBe(3);
  });

  it("cancel outside a gesture is a no-op; inside a gesture it sends a cancel item and clears activeGesture", async () => {
    const receiver = manualLaneReceiver<number, undefined>();
    const lane = createGestureSampleLaneV1<number, undefined>({ send: receiver.send.bind(receiver) });
    lane.cancel(null);
    expect(receiver.sent).toEqual([]);
    expect(lane.activeGesture()).toBeNull();

    lane.begin(5, 0, undefined);
    expect(lane.activeGesture()).toBe(5);
    lane.cancel(9);
    expect(lane.activeGesture()).toBeNull();
    await receiver.drain();
    expect(receiver.sent.map((item) => item.phase)).toEqual(["begin", "cancel"]);
    expect(receiver.sent[1]).toEqual({ phase: "cancel", gestureId: 5, sample: 9 });
  });

  it("overflow newest keeps a stalled batch at maxBatch by dropping its oldest samples", async () => {
    const receiver = manualLaneReceiver<number, void>();
    const lane = createGestureSampleLaneV1<number, void>({ send: receiver.send.bind(receiver), maxBatch: 3, overflow: () => "newest" });
    lane.begin(1, 0, undefined);
    for (let sample = 1; sample <= 7; sample += 1) lane.offer(sample);
    expect(lane.owed()).toBe(3);
    await receiver.drain();
    expect(receiver.sent.filter((item) => item.phase === "live")).toEqual([{ phase: "live", gestureId: 1, samples: [5, 6, 7] }]);
  });

  it("drop closes the active gesture without a wire item and outside a gesture is a no-op", async () => {
    const receiver = manualLaneReceiver<number, undefined>();
    const lane = createGestureSampleLaneV1<number, undefined>({ send: receiver.send.bind(receiver) });
    lane.drop();
    lane.begin(7, 0, undefined);
    lane.drop();
    expect(lane.activeGesture()).toBeNull();
    lane.end(1, undefined);
    await receiver.drain();
    expect(receiver.sent.map((item) => item.phase)).toEqual(["begin"]);
  });

  it("keeps owed(), sent() and inFlight() consistent with what has actually gone out", async () => {
    const receiver = manualLaneReceiver<number, void>();
    const lane = createGestureSampleLaneV1<number, void>({ send: receiver.send.bind(receiver) });
    expect(lane.owed()).toBe(0);
    expect(lane.sent()).toBe(0);
    expect(lane.inFlight()).toBe(false);
    lane.offer(1);
    expect(lane.inFlight()).toBe(true);
    expect(lane.sent()).toBe(1);
    lane.offer(2);
    lane.offer(3);
    expect(lane.owed()).toBe(2);
    await receiver.drain();
    expect(lane.owed()).toBe(0);
    expect(lane.inFlight()).toBe(false);
    expect(lane.sent()).toBe(2);
  });
});
//#endregion 🖱️L4 gesture sample lane

//#region 🔐️IdentitySettle
describe("🔐️ identity gate", () => {
  for (const row of identityGate.cases) {
    it(row.name, () => {
      expect(inputAwaitsHubIdentityV1(row.gate)).toBe(row.awaits);
    });
  }

  it("wakes every waiter on settle, in arrival order, and forgets them", async () => {
    const settle = createHubIdentitySettleV1();
    const order: string[] = [];
    const first = settle.wait(60_000).then((outcome) => order.push(`a:${outcome}`));
    const second = settle.wait(60_000).then((outcome) => order.push(`b:${outcome}`));
    expect(settle.waiting()).toBe(2);
    settle.settle();
    await Promise.all([first, second]);
    expect(order).toEqual(["a:settled", "b:settled"]);
    expect(settle.waiting()).toBe(0);
  });

  it("releases a waiter at its bound, and a settle after that changes nothing", async () => {
    const timers: (() => void)[] = [];
    const settle = createHubIdentitySettleV1((run) => timers.push(run), () => {});
    const waited = settle.wait(5_000);
    timers[0]!();
    expect(await waited).toBe("bounded");
    settle.settle();
    expect(settle.waiting()).toBe(0);
  });

  it("releases a waiter whose signal aborts, and an already-aborted signal never waits", async () => {
    const settle = createHubIdentitySettleV1();
    const controller = new AbortController();
    const waited = settle.wait(60_000, controller.signal);
    controller.abort();
    expect(await waited).toBe("cancelled");
    expect(await settle.wait(60_000, controller.signal)).toBe("cancelled");
    expect(settle.waiting()).toBe(0);
  });

  it("tells the human in both languages that the input follows", () => {
    expect(inputIdentitySettleNoticeTextV1("en")).toMatch(/sign-in/u);
    expect(inputIdentitySettleNoticeTextV1("de")).toMatch(/Anmeldung/u);
  });
});
//#endregion 🔐️IdentitySettle

describe("key commands share the gesture lane's order", () => {
  it("runs a key command only after every press and release the lane already owes, and before what follows it", async () => {
    const events: string[] = [];
    const releases: Array<() => void> = [];
    const lane = createGestureSampleLaneV1<number, void>({ send: item => { events.push(`send:${item.phase}`); return new Promise<void>(resolve => { releases.push(resolve); }); } });
    registerGestureLaneV1(gestureRoot, lane as never);
    lane.begin(1, 1, undefined);
    lane.end(1, undefined);
    lane.begin(2, 2, undefined);
    const key = runAfterGestureLanesV1(gestureRoot, async () => { events.push("key"); });
    lane.end(2, undefined);
    for (let turn = 0; turn < 8; turn += 1) {
      await new Promise(resolve => setTimeout(resolve, 0));
      releases.shift()?.();
    }
    await key;
    expect(events).toEqual(["send:begin", "send:end", "send:begin", "key", "send:end"]);
  });

  it("holds early gesture lanes at a key barrier until the key finishes", async () => {
    const events: string[] = [];
    const firstBegin = Promise.withResolvers<void>();
    const secondBegin = Promise.withResolvers<void>();
    const finishShortcut = Promise.withResolvers<void>();
    const turn = () => new Promise(resolve => setTimeout(resolve, 0));
    const first = createGestureSampleLaneV1<number, void>({ send: item => {
      events.push(`first:${item.phase}`);
      if (item.phase === "begin") return firstBegin.promise;
    } });
    const second = createGestureSampleLaneV1<number, void>({ send: item => {
      events.push(`second:${item.phase}`);
      return secondBegin.promise;
    } });
    registerGestureLaneV1(gestureRoot, first as never);
    registerGestureLaneV1(gestureRoot, second as never);
    first.begin(1, 1, undefined);
    second.begin(2, 2, undefined);
    const shortcut = runAfterGestureLanesV1(gestureRoot, () => {
      events.push("shortcut");
      return finishShortcut.promise;
    });
    first.end(1, undefined);
    firstBegin.resolve();
    await turn();
    const beforeLastRelease = events.slice();
    const independentShell: string[] = [];
    await runAfterGestureLanesV1({}, async () => { independentShell.push("shortcut"); });
    secondBegin.resolve();
    await turn();
    const whileShortcutRuns = events.slice();
    finishShortcut.resolve();
    await shortcut;
    await turn();
    expect({ independentShell, beforeLastRelease, whileShortcutRuns, afterShortcut: events }).toEqual(gestureBarrier);
  });


  it("orders the viewport send lane's press and release around a tool key", async () => {
    const events: string[] = [];
    const keyAt = Promise.withResolvers<void>();
    const press = Promise.withResolvers<void>();
    const finishKey = Promise.withResolvers<void>();
    const viewport = createSendLaneV1();
    const detach = registerGestureLaneV1(gestureRoot, viewport);
    try {
      void viewport(() => { events.push("first:begin"); return press.promise; });
      const key = runAfterGestureLanesV1(gestureRoot, () => {
        events.push("shortcut");
        keyAt.resolve();
        return finishKey.promise;
      });
      const release = viewport(() => { events.push("first:end"); });
      expect(events).toEqual(gestureBarrier.beforeLastRelease.filter(event => event !== "second:begin"));
      press.resolve();
      await keyAt.promise;
      expect(events).toEqual(gestureBarrier.whileShortcutRuns.filter(event => event !== "second:begin"));
      finishKey.resolve();
      await Promise.all([key, release]);
      expect(events).toEqual(gestureBarrier.afterShortcut.filter(event => event !== "second:begin"));
    } finally {
      press.resolve();
      finishKey.resolve();
      detach?.();
    }
  });

  it("holds back no key of one shell for a busy lane of another", async () => {
    const other = {};
    const held = Promise.withResolvers<void>();
    const lane = createSendLaneV1();
    const detach = registerGestureLaneV1(other, lane);
    try {
      void lane(() => held.promise);
      const order: string[] = [];
      await runAfterGestureLanesV1(gestureRoot, async () => { order.push("key"); });
      expect(order).toEqual(["key"]);
    } finally {
      held.resolve();
      detach();
    }
  });

  it("holds the press that follows a tool key, though no lane was busy", async () => {
    const root = {};
    const events: string[] = [];
    const chosen = Promise.withResolvers<void>();
    const lane = createSendLaneV1();
    const detach = registerGestureLaneV1(root, lane);
    try {
      const key = runAfterGestureLanesV1(root, () => { events.push("choose"); return chosen.promise.then(() => { events.push("chosen"); }); }, true);
      const press = lane(() => { events.push("press"); });
      await new Promise(resolve => setTimeout(resolve, 0));
      expect(events).toEqual(["choose"]);
      chosen.resolve();
      await Promise.all([key, press]);
      expect(events).toEqual(["choose", "chosen", "press"]);
    } finally {
      chosen.resolve();
      detach();
    }
  });

  it("lets no tool click overtake six queued strokes, and holds the press that follows it", async () => {
    const root = {}, shell = {}, events: string[] = [];
    const lane = createSendLaneV1();
    const detach = registerGestureLaneV1(root, lane);
    try {
      const strokes = [1, 2, 3, 4, 5, 6].map(stroke => lane(() => new Promise<void>(resolve => setTimeout(() => { events.push(`stroke-${stroke}`); resolve(); }, 0))));
      const click = toolClickInTurnV1(root, shell, "canvas", { args: { utilityId: "shapeRect", expectedGeneration: 3 } }, async inTurn => {
        expect(Object.keys(inTurn.args as object)).toEqual(["utilityId"]);
        expect(toolClickInTurnV1(root, shell, "canvas", inTurn, async () => {})).toBeUndefined();
        events.push("tool");
      });
      const press = lane(() => { events.push("press"); });
      await Promise.all([...strokes, click, press]);
      expect(events).toEqual(["stroke-1", "stroke-2", "stroke-3", "stroke-4", "stroke-5", "stroke-6", "tool", "press"]);
    } finally {
      detach();
    }
  });

  it("does not make a tool switch wait that is asked from inside a key's turn, or by a program", async () => {
    const root = {}, shell = {};
    const detach = registerGestureLaneV1(root, createSendLaneV1());
    try {
      let nested: unknown = "not run";
      await runAfterGestureLanesV1(root, async () => { nested = toolClickInTurnV1(root, shell, "canvas", { args: { utilityId: "pen" } }, async () => {}); }, true);
      expect(nested).toBeUndefined();
      expect(toolClickInTurnV1(root, shell, "canvas", { args: { utilityId: "pen" }, provenance: { origin: "program" } }, async () => {})).toBeUndefined();
    } finally {
      detach();
    }
  });

  it("runs a key command at once when no lane is busy", async () => {
    const order: string[] = [];
    await runAfterGestureLanesV1(gestureRoot, async () => { order.push("key"); });
    expect(order).toEqual(["key"]);
  });
});

it("keeps app tools and exact-window utilities independent", () => {
  const { windowId, otherWindowId, activeToolId, nextToolId, utilityId, otherUtilityId } = controlScope;
  const utilities = new Map([[otherWindowId, otherUtilityId]]);
  const writeUtilityRegister = vi.fn<UtilityEffectInput["writeUtilityRegister"]>();
  writeUtilityRegister.mockImplementation((id, utility) => {
    if (utility) utilities.set(id, utility);
    return createVersionedRegisterV1(utility).write(utility, null);
  });
  const toolCell = createVersionedRegisterV1<string | null>(activeToolId);
  const writeToolRegister = vi.fn<ToolEffectInput["writeToolRegister"]>((id, generation, target) => (target ?? toolCell).write(id, generation));
  const view: UtilityEffectInput["nextViewState"] = { locale: "en", terminology: "native", activeToolId };
  const windows = [windowId, otherWindowId].map(id => ({ id, windowKindId: id, bodyKey: id }));
  const app = {
    windowKinds: [
      { id: windowId, utilities: [utilityId] },
      { id: otherWindowId, utilities: [otherUtilityId] },
    ],
    utilities: [{ id: utilityId }, { id: otherUtilityId }],
    tools: [{ id: activeToolId }, { id: nextToolId }],
  };
  const program: UtilityEffectInput["program"] = {
    session: { app, viewState: view } as UtilityEffectInput["program"]["session"],
    spawnedId: null, windows, hostId: id => id, extraInstances: [], toolCell,
  };
  const afterUtility = applySetActiveUtilityEffect({
    program, writeUtilityRegister, activeWindowIdRef: { current: windowId },
    effect: { setActiveUtility: { windowId, utilityId } }, nextViewState: view, answeredSeq: null,
  });
  const afterTool = applySetActiveToolEffect({
    program, writeToolRegister, effect: { setActiveTool: { toolId: nextToolId } }, nextViewState: afterUtility, answeredSeq: null,
  });
  expect(afterUtility).toEqual({ ...view, activeUtilityId: utilityId, activeUtilityByWindowId: { [windowId]: utilityId } });
  expect(afterTool).toEqual({ viewState: { ...afterUtility, activeToolId: nextToolId }, changed: true });
  expect(writeUtilityRegister.mock.calls).toEqual([[windowId, utilityId, null]]);
  expect(writeToolRegister.mock.calls).toEqual([[nextToolId, null, toolCell]]);
  expect(toolCell.read().value).toBe(nextToolId);
  expect(Object.fromEntries(utilities)).toEqual({ [windowId]: utilityId, [otherWindowId]: otherUtilityId });
  let current = afterTool.viewState;
  for (const { requested, active, changed } of controlScope.toolRequests) {
    const result = applySetActiveToolEffect({
      program, writeToolRegister, effect: { setActiveTool: { toolId: requested } }, nextViewState: current, answeredSeq: null,
    });
    expect(result.changed).toBe(changed);
    expect(result.viewState.activeToolId ?? null).toBe(active);
    expect(toolCell.read().value).toBe(active);
    current = result.viewState;
  }
});
