import { deepStrictEqual } from "node:assert/strict";
import drafts from "./drafts.json" with { type: "json" };
import sequence from "./registers.json" with { type: "json" };
import * as ModuleUnderTest from "@semio-tech/framework/shell";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

type TestSource = { readonly directory: string; readonly url: string };

export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: Pick<typeof import("@semio-tech/framework/shell"), "reduce" | "defaultShellState">, source: TestSource): Promise<void> {
  const { reduce, defaultShellState } = dependencies;

  const { describe, expect, it } = vitest;

  describe("@semio-tech/framework-os-shell reduce", () => {
    it("retains independent app and window choices through changes, repeats and clears", () => {
      let state = defaultShellState();
      state.activeWindowId = "left";
      for (const step of sequence) {
        const result = reduce(state, step.command as ModuleUnderTest.ShellCommand, 1000);
        if (!result.ok) throw new Error(JSON.stringify(result.error));
        state = result.state;
        expect(state.activeToolId).toBe(step.tool);
        expect(state.activeUtilityByWindow).toEqual(step.windows);
        expect(result.events.map(event => event.type)).toEqual(step.event ? [step.event, "applied"] : ["applied"]);
      }
    });

    it("keeps app command drafts independent of window action drafts", () => {
      let state = defaultShellState();
      for (const step of drafts) {
        const previous = structuredClone(state);
        const result = reduce(state, step.command as ModuleUnderTest.ShellCommand, 1000);
        if (!result.ok) throw new Error(JSON.stringify(result.error));
        deepStrictEqual(state, previous);
        state = result.state;
        expect(state.stagedActionArgs).toEqual(step.windows);
        expect(state.stagedCommandArgs).toEqual(step.commands);
      }
    });

    it("is pure and increments revision", () => {
      const state = defaultShellState();
      const result = reduce(state, { type: "setSearchOpen", open: true }, 1000);
      expect(result.ok).toBe(true);
      if (!result.ok) throw new Error("unreachable");
      expect(result.state.revision).toBe(state.revision + 1);
      expect(result.state.searchOpen).toBe(true);
      expect(state.searchOpen).toBe(false);
    });

    it("rejects leave state untouched and report a typed error", () => {
      const state = defaultShellState();
      const result = reduce(state, { type: "selectConflict", conflictId: "missing" }, 1000);
      expect(result.ok).toBe(false);
      if (result.ok) throw new Error("unreachable");
      expect(result.error).toEqual({ kind: "unknownConflict", conflictId: "missing" });
    });

    it("re-derives every shared fixture (Rust/TS parity)", async () => {
      const { readdirSync, readFileSync } = await import("node:fs");
      const { fileURLToPath } = await import("node:url");
      const { dirname, join } = await import("node:path");
      const here = dirname(fileURLToPath(source.url));
      const fixturesDir = join(here, "🧪️tests/🧫️fixtures");
      const files = readdirSync(fixturesDir).filter((name) => name.endsWith(".json"));
      expect(files.length).toBeGreaterThanOrEqual(65);

      for (const file of files) {
        const fixture = JSON.parse(readFileSync(join(fixturesDir, file), "utf8"));
        const result = reduce(fixture.state, fixture.command, 1_700_000_000_000);
        if ("error" in fixture.expected) {
          expect(result.ok, `${fixture.name}: expected an error`).toBe(false);
          if (!result.ok) expect(result.error, `${fixture.name} error mismatch`).toEqual(fixture.expected.error);
        } else {
          expect(result.ok, `${fixture.name}: expected ok`).toBe(true);
          if (result.ok) {
            expect(result.state, `${fixture.name} state mismatch`).toEqual(fixture.expected.state);
            expect(result.events, `${fixture.name} events mismatch`).toEqual(fixture.expected.events);
          }
        }
      }
    });
  });

}

const moduleUnderTestUrl = pathToFileURL(resolve(import.meta.dirname, "../../🟦️.ts")).href;
const moduleUnderTestDirectory = resolve(import.meta.dirname, "../..");
const vitestApi = await import("vitest");
await registerTests1(vitestApi, { reduce: ModuleUnderTest.reduce, defaultShellState: ModuleUnderTest.defaultShellState }, { directory: moduleUnderTestDirectory, url: moduleUnderTestUrl });
