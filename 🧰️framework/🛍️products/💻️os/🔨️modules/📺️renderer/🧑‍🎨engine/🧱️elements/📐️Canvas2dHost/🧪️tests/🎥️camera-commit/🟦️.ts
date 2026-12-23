import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CAMERA_SYNC_DEBOUNCE_MS, createCameraCommitV1 } from "../../🟢️shared/🟦️.tsx";
import cases from "../🧫️fixtures/🎥️camera-commit.json";

const pointer = (type: string) => Object.assign(new Event(type, { bubbles: true }), { pointerId: 1 });

describe("🎥️ camera commit schedule", () => {
  beforeEach(() => vi.useFakeTimers({ now: 0 }));
  afterEach(() => vi.useRealTimers());

  it("waits 120 ms of quiet", () => expect(CAMERA_SYNC_DEBOUNCE_MS).toBe(120));

  for (const row of cases) it(row.name, () => {
    const commits: [number, boolean][] = [];
    const surface = document.body.appendChild(document.createElement("div"));
    const commit = createCameraCommitV1((urgent) => commits.push([Date.now(), urgent]));
    const unwatch = commit.watch(() => surface);
    for (const [step, value] of row.steps as [string, string | number | undefined][]) {
      if (step === "move") commit.due();
      else if (step === "wait") vi.advanceTimersByTime(value as number);
      else if (step === "flush") commit.flush();
      else if (step === "abandon") commit.abandon();
      else if (step === "down") (value === "surface" ? surface : document.body).dispatchEvent(pointer("pointerdown"));
      else if (step === "up") surface.dispatchEvent(pointer("pointerup"));
      else if (step === "key") window.dispatchEvent(new KeyboardEvent("keydown", { repeat: value === "repeat" }));
      else window.dispatchEvent(new Event("blur"));
    }
    expect(commits).toEqual(row.commits);
    unwatch();
    surface.remove();
  });
});
