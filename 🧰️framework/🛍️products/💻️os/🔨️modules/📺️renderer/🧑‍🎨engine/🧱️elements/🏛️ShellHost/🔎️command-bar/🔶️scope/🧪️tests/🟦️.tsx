/** ⏳️ The notice of an opening example stays while its load runs and is withdrawn when the load settled, failed or was cancelled; a refused example says so.
 * @see ../🟦️.tsx */
import { afterEach, describe, expect, it, vi } from "vitest";
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { documentActivationLabel, type ActionDispatchLifecycleV1 } from "@semio-tech/framework";
import { useScopeState } from "../🟦️.tsx";
import { supersedeGateV1 } from "../../../../🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import { createDocumentSwitchesV1 } from "../../../🔀️document-switch/🟦️.ts";
import { inputRefusalNoticeTextV1 } from "../../../🎯️input-ledger/🟦️.ts";
import roleCases from "./🔣️.json";
import lifetime from "./🧫️example-retirement.json";

afterEach(cleanup);

const openingStateV1 = { subscribe: () => () => {}, active: () => false };

function shell(locale: "en" | "de") {
  const shown: [string, string][] = [];
  const loads: { resolve(outcome: unknown): void; reject(error: Error): void }[] = [];
  const held = new Set<string>();
  const dispatched = vi.fn((_action: unknown, _lifecycle: ActionDispatchLifecycleV1) => new Promise((resolve, reject) => { loads.push({ resolve, reject }); }));
  const app = { id: "editor", controllerId: "rewrite", modes: [], windowKinds: [], commands: [], actions: [], dialect: undefined };
  const core = {
    uiLocale: locale, uiTerminology: undefined, session: { app, viewState: {} }, focusedApp: app, focusedProgram: { pluginId: "trinity", instanceId: 1, appId: "editor", spawnedId: null },
    loadedPlugins: [{ handle: { pluginId: "trinity" }, manifest: { apps: [], examples: [] } }], localPrograms: [], osCommands: [], controlKeybindings: new Map(), locks: {}, extraWindowInstances: [],
    exampleOptionsRef: { current: [] }, committedExamplesByProgramRef: { current: new Map() }, openDocumentSessionsRef: { current: new Map() }, sharedSpaceAccessRef: { current: new Map() },
    artifactCreationChoiceRevisionRef: { current: undefined }, appLabelsOverlay: undefined, activateOnDemand: vi.fn(),
    onAction: dispatched, onActionStable: dispatched,
    documents: { openingStateV1, documentSwitchesV1: createDocumentSwitchesV1() }, sessionRef: { current: null },
    showTransientNotice: (message: string, kind: string) => void shown.push([kind, message]),
    holdTransientNotice: (message: string) => { held.add(message); return () => void held.delete(message); },
  };
  const hook: { current?: ReturnType<typeof useScopeState> } = {};
  function Probe(): null { hook.current = useScopeState({ core } as unknown as Parameters<typeof useScopeState>[0]); return null; }
  const view = render(<Probe />);
  const open = async (exampleId: string) => {
    const before = loads.length;
    let opening: Promise<unknown> | undefined;
    await act(async () => { opening = hook.current!.dispatchActiveExample(exampleId)?.catch(() => undefined); });
    await act(() => vi.waitFor(() => expect(loads.length).toBeGreaterThan(before)));
    return { settled: async (settle: () => void) => { await act(async () => { settle(); await opening; }); } };
  };
  const opening = (example: string) => documentActivationLabel("openingExample", locale, { example });
  return { shown, loads, held, open, opening, core, hook, rerender: () => view.rerender(<Probe />), unmount: view.unmount };
}

describe("⏳️ the opening notice of an example", () => {
  it("captures the exact originating program on the action", async () => {
    const host = shell("en");
    const load = await host.open("demo");
    expect(host.core.onActionStable).toHaveBeenCalledWith(expect.objectContaining({ action: "setActiveExample", targetProgram: { pluginId: "trinity", appId: "editor", instanceId: 1, spawnedId: null } }), expect.objectContaining({ awaitCompletion: true }));
    await load.settled(() => host.loads[0]!.resolve({ kind: "applied" }));
  });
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
    expect(host.shown).toEqual([["error", documentActivationLabel("exampleRefused", "en", { example: "demo", reason: inputRefusalNoticeTextV1("dispatch-failed", "en") })]]);
  });

  it("does not dispatch when the editor closes during the replacement risk read", async () => {
    const host = shell("en");
    let answer!: (atRisk: boolean) => void;
    const gate = supersedeGateV1(host.core.sessionRef);
    gate.connect({ capture: () => ({ name: "drawing", alive: () => true, current: () => true, atRisk: () => new Promise(resolve => { answer = resolve; }), save: async () => "saved" }) });
    let pending!: Promise<unknown>;
    await act(async () => { pending = host.hook.current!.dispatchActiveExample("demo")!; });
    await act(() => vi.waitFor(() => expect(answer).toBeTypeOf("function")));
    host.unmount();
    expect(host.core.documents.documentSwitchesV1.current() !== null).toBe(lifetime.retired.switchActive);
    await act(async () => { answer(false); await new Promise(resolve => setTimeout(resolve, 0)); });
    const dispatched = host.core.onAction.mock.calls.length;
    if (host.loads.length) host.loads[0]!.resolve({ kind: "applied" });
    await act(async () => { await pending; });
    expect(dispatched).toBe(lifetime.retired.dispatches);
    expect(gate.current()).toBeNull();
  });

  it("keeps a pending choice through a same-owner rerender", async () => {
    const host = shell("en");
    const load = await host.open("demo");
    host.core.focusedProgram = { ...host.core.focusedProgram };
    host.rerender();
    expect(host.held.size).toBe(lifetime.stable.notices);
    expect(host.core.documents.documentSwitchesV1.current() !== null).toBe(lifetime.stable.switchActive);
    await load.settled(() => host.loads[0]!.resolve({ kind: "applied" }));
  });

  it("retires a pending notice when another program gains focus", async () => {
    const host = shell("en");
    const load = await host.open("demo");
    const lifecycle = host.core.onAction.mock.calls[0]![1], cancel = vi.fn();
    lifecycle.started({ operationId: "1", generation: "1", cancel });
    expect(lifecycle.isCurrent?.()).toBe(true);
    host.core.focusedProgram = { ...host.core.focusedProgram, instanceId: 2 };
    host.rerender();
    expect(host.core.documents.documentSwitchesV1.current() !== null).toBe(lifetime.retired.switchActive);
    expect(host.held.size).toBe(0);
    expect(lifecycle.isCurrent?.()).toBe(false);
    await load.settled(() => host.loads[0]!.resolve({ kind: "refused", reason: "not-applied" }));
    expect(cancel).toHaveBeenCalledOnce();
    expect(host.shown).toEqual([]);
  });

  it("retires the opening notice and late refusal when its editor closes", async () => {
    const host = shell("en");
    const load = await host.open("demo");
    expect(host.held.size).toBe(1);
    host.unmount();
    expect(host.held.size).toBe(0);
    await load.settled(() => host.loads[0]!.resolve({ kind: "refused", reason: "not-applied" }));
    expect(host.shown).toEqual([]);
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

describe("👁️ the role switcher's accessible names", () => {
  for (const row of roleCases) for (const mobile of [false, true]) {
    it(`names the ${mobile ? "compact" : "desktop"} controls in ${row.locale}`, () => {
      const dialect = { artifactKind: "fixture.shape", standard: "1", subset: "*" };
      const label = (en: string, de: string) => ({ native: { en, de }, reuse: { en, de } });
      const base = { controllerId: "fixture", dialect, modes: [], windowKinds: [], commands: [], actions: [] };
      const editor = { ...base, id: "editor", role: "editor", label: label("Editor", "Bearbeiten") };
      const viewer = { ...base, id: "viewer", role: "viewer", label: label("Viewer", "Betrachter") };
      const core = {
        documents: { openingStateV1 }, mobile, uiLocale: row.locale, uiTerminology: "native", session: { app: viewer, viewState: {} }, focusedApp: viewer,
        focusedProgram: { pluginId: "fixture", instanceId: 1, appId: "viewer", spawnedId: null },
        loadedPlugins: [{ handle: { pluginId: "fixture" }, manifest: { apps: [editor, viewer], examples: [] } }],
        localPrograms: [], osCommands: [], controlKeybindings: new Map(), locks: {}, extraWindowInstances: [],
        exampleOptionsRef: { current: [] }, committedExamplesByProgramRef: { current: new Map() }, openDocumentSessionsRef: { current: new Map() },
        sharedSpaceAccessRef: { current: new Map() }, artifactCreationChoiceRevisionRef: { current: undefined },
        switchToSessionRole: vi.fn(async () => {}),
      };
      function Probe() { return useScopeState({ core } as unknown as Parameters<typeof useScopeState>[0]).roleSwitcherElement; }
      const view = render(<Probe />);
      expect(view.getByRole("group", { name: row.group })).toBeTruthy();
      for (const [role, name] of [["editor", row.editor], ["viewer", row.viewer]] as const) {
        const button = view.getByRole("button", { name });
        expect(button.getAttribute("data-role")).toBe(role);
        expect(button.getAttribute("aria-pressed")).toBe(String(role === "viewer"));
        expect(button.querySelector("[data-slot=inline-label]")?.textContent?.trim() ?? "").toBe(mobile ? "" : name);
        expect(button.getAttribute("aria-label")).toBe(mobile ? name : null);
        if (role === "editor") expect(button.getAttribute("title")).toBe(mobile ? name : null);
      }
      const active = view.getByRole("button", { name: row.viewer });
      expect(active.getAttribute("aria-description")).toBe(row.hint);
      expect(active.getAttribute("title")).toBe(row.hint);
    });
  }
});
