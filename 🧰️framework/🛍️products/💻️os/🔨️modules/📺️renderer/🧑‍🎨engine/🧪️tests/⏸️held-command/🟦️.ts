/** ⏸️ The held press on a fake clock: what is sent for presses, frames, releases, a commit from elsewhere and a cancel. The draw twin replays the same `sent` rows. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it, vi } from "vitest";
import { actsOncePerPressV1, createHeldCommandsV1 } from "../../🧱️elements/🏛️ShellHost/⏸️held-command/🟦️.ts";
import fixture from "../../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🕹️nudge-selection/🧪️tests/🧫️fixtures/⏸️hold.json";

afterEach(() => vi.useRealTimers());

describe("a held command", () => {
  for (const entry of fixture.cases) {
    it(entry.name, async () => {
      vi.useFakeTimers();
      const held = createHeldCommandsV1((flush) => setTimeout(flush, 16));
      const owner = { shell: {}, pluginId: "draw", appId: "editor", instanceId: 1, windowId: "canvas" };
      const sent: unknown[][] = [];
      for (const [verb, key, command] of entry.events as string[][]) {
        if (verb === "press") held.press(key!, command!, async (step) => void sent.push(step.hold === "step" ? [command, "step", step.times] : [command, step.hold]), owner);
        else if (verb === "release") held.release(key!);
        else if (verb === "commit") held.commit();
        else if (verb === "cancel") held.cancel();
        else await vi.advanceTimersByTimeAsync(16);
      }
      expect(sent).toEqual(entry.sent);
      expect(held.open()).toBe(false);
    });
  }
});

const drawManifest = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs");

describe("a held chord that acts once per press", () => {
  for (const entry of fixture.once.cases) it(entry.name, () => expect(actsOncePerPressV1(entry.verb, fixture.once.commands)).toBe(entry.once));

  it("draw declares every such command as one that changes the document", () => {
    const manifest = readFileSync(drawManifest, "utf8");
    for (const verb of fixture.once.draw) expect([verb, new RegExp(`CommandDefinition::bounded_catalog\\("${verb}"[^\\n]*ActionKind::Mutation`).test(manifest)]).toEqual([verb, true]);
  });
});
