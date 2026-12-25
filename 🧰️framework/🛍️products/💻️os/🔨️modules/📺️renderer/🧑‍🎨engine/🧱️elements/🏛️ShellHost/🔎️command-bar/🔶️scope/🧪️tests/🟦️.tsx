/** ⏳️ The notice of an opening example stays while its load runs and is withdrawn when the load settled, failed or was cancelled; a refused example says so.
 * @see ../🟦️.tsx */
import { afterEach, describe, expect, it, vi } from "vitest";
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { documentActivationLabel } from "@semio-tech/framework";
import { useScopeState } from "../🟦️.tsx";

afterEach(cleanup);

function shell(locale: "en" | "de") {
  const shown: [string, string][] = [];
  const loads: { resolve(outcome: unknown): void; reject(error: Error): void }[] = [];
  const held = new Set<string>();
  const app = { id: "editor", controllerId: "rewrite", modes: [], windowKinds: [], commands: [], actions: [], dialect: undefined };
  const core = {
    uiLocale: locale, uiTerminology: undefined, session: { app, viewState: {} }, focusedApp: app, focusedProgram: { pluginId: "trinity", instanceId: 1, appId: "editor", spawnedId: null },
    loadedPlugins: [{ handle: { pluginId: "trinity" }, manifest: { apps: [], examples: [] } }], localPrograms: [], osCommands: [], controlKeybindings: new Map(), locks: {}, extraWindowInstances: [],
    exampleOptionsRef: { current: [] }, committedExamplesByProgramRef: { current: new Map() }, openDocumentSessionsRef: { current: new Map() }, sharedSpaceAccessRef: { current: new Map() },
    artifactCreationChoiceRevisionRef: { current: undefined }, appLabelsOverlay: undefined, activateOnDemand: vi.fn(),
    onAction: vi.fn(() => new Promise((resolve, reject) => { loads.push({ resolve, reject }); })),
    showTransientNotice: (message: string, kind: string) => void shown.push([kind, message]),
    holdTransientNotice: (message: string) => { held.add(message); return () => void held.delete(message); },
  };
  const hook: { current?: ReturnType<typeof useScopeState> } = {};
  function Probe(): null { hook.current = useScopeState({ core } as unknown as Parameters<typeof useScopeState>[0]); return null; }
  render(<Probe />);
  const open = async (exampleId: string) => {
    const before = loads.length;
    let opening: Promise<unknown> | undefined;
    await act(async () => { opening = hook.current!.dispatchActiveExample(exampleId)?.catch(() => undefined); });
    await act(() => vi.waitFor(() => expect(loads.length).toBeGreaterThan(before)));
    return { settled: async (settle: () => void) => { await act(async () => { settle(); await opening; }); } };
  };
  const opening = (example: string) => documentActivationLabel("openingExample", locale, { example });
  return { shown, loads, held, open, opening };
}

describe("⏳️ the opening notice of an example", () => {
  for (const locale of ["en", "de"] as const) {
    it(`stays while the load runs and leaves when it settled (${locale})`, async () => {
      const host = shell(locale);
      const load = await host.open("demo");
      expect([...host.held]).toEqual([host.opening("demo")]);
      await load.settled(() => host.loads[0]!.resolve({ kind: "applied" }));
      expect(host.held.size).toBe(0);
      expect(host.shown).toEqual([]);
    });

    it(`gives way to the reason when the app refuses the example (${locale})`, async () => {
      const host = shell(locale);
      const load = await host.open("demo");
      await load.settled(() => host.loads[0]!.resolve({ kind: "refused", reason: "not-applied" }));
      expect(host.held.size).toBe(0);
      expect(host.shown).toHaveLength(1);
      expect(host.shown[0]![0]).toBe("error");
      expect(host.shown[0]![1]).toContain("demo");
    });
  }

  it("leaves when the load failed", async () => {
    const host = shell("en");
    const load = await host.open("demo");
    await load.settled(() => host.loads[0]!.reject(new Error("broken")));
    expect(host.held.size).toBe(0);
    expect(host.shown).toEqual([["error", documentActivationLabel("exampleRefused", "en", { example: "demo", reason: "broken" })]]);
  });

  it("leaves when another choice cancels the load, and the cancelled load says nothing", async () => {
    const host = shell("en");
    const first = await host.open("demo");
    await host.open("");
    expect(host.held.size).toBe(0);
    await first.settled(() => host.loads[0]!.reject(new Error("superseded")));
    expect(host.shown).toEqual([]);
  });
});
