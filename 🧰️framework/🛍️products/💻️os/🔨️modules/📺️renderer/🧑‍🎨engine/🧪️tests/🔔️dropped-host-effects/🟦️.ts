/** 🔔️ The effect executor reports what a person loses when the owner check discards a pass, stays silent for work nobody asked
 * for, keeps a program's own first follow-up once its document is mounted and ignores an overtaken utility answer. */
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import { createToolRegistersV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import controlScope from "../🧫️fixtures/🪟️control-scope/🔣️.json";
import vocabulary from "../../🧱️elements/🏛️ShellHost/📣️dropped-host-effects/🔣️.json";
import { droppedHostEffectsNoticeTextV1, reportDroppedHostEffectsV1 } from "../../🧱️elements/🏛️ShellHost/📣️dropped-host-effects/🟦️.ts";
import { noteAuthorUtilityV1 } from "../../🧱️elements/🏛️ShellHost/🎯️requested-utility/🙋️author-choice/🟦️.ts";
import { useApplyHostEffects } from "../../🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts";

const ORIGIN = { pluginId: "p", appId: "a", controllerId: "c", sessionInstanceId: 1, document: null };
const MOUNTED = { ...ORIGIN, document: { runtimeKey: "r", clientInstanceId: "i", scope: null } };
const INPUTS = [{ inputSeq: 1, origin: "user", causedBy: null }, { inputSeq: 2, origin: "guest", causedBy: null }] as const;

function executor(current: (owner: any, call: number) => boolean, spawned = false) {
  const notices: string[] = [], registers: string[] = [], owners: any[] = [];
  let calls = 0;
  const utilities = ["select", "wall", controlScope.utilityId];
  const session = {
    pluginId: "p", instanceId: 1, viewState: { windowId: "w" },
    app: { id: "a", controllerId: "c", windowKinds: [{ id: "w", utilities }], utilities: utilities.map(id => ({ id })), tools: [{ id: controlScope.nextToolId }] },
  };
  const primary = spawned ? { ...session, instanceId: 2 } : session;
  const core: any = {
    documents: { documentSwitchesV1: { choiceMark: () => ({ running: false, made: 0 }) } },
    toolRegisters: createToolRegistersV1(), hostMode: true, extraWindowInstancesRef: { current: [] }, mountedWindowIdsRef: { current: new Set(["w", "other::w"]) },
    spawnedWorkspacesRef: { current: { read: () => ({ windows: [{ id: "w", windowKindId: "w" }] }) } },
    writeToolRegister: (value: string | null, expected: null, cell: ReturnType<ReturnType<typeof createToolRegistersV1>["forApp"]>) => cell.write(value, expected),
    applyHostEffectsRef: { current: async () => {} }, contributorInstancesRef: { current: new Map() }, sealedInstancesRef: { current: { sealed: () => false } },
    dropForSealedInstance: () => false, isCurrentEffectOwner: (owner: any) => (owners.push(owner), current(owner, calls++)), uiLocaleRef: { current: "en" },
    showTransientNoticeRef: { current: (message: string) => notices.push(message) }, inputLedgerRef: { current: { recent: () => INPUTS } },
    captureProgramEffectOwner: () => ({ presentation: MOUNTED, source: MOUNTED }), loadedPluginsRef: { current: [] }, loadedPlugins: [],
    activeWindowIdRef: { current: "w" }, writeUtilityRegister: (windowId: string, utilityId: string | null) => { registers.push(`${windowId}:${utilityId}`); return { kind: "applied" }; },
    dispatch: () => {}, shellStateRef: { current: { pluginRuntime: { session: primary } } }, sessionRef: { current: primary },
    spawnedAppsRef: { current: spawned ? [{ id: "other", pluginId: "p", appId: "a", instanceId: 1 }] : [] },
  };
  renderToString(createElement(() => { useApplyHostEffects(core); return null; }));
  const run = (effects: readonly unknown[], inputSeq: number | null, origin: unknown = null) => core.applyHostEffectsRef.current(effects, session, { kind: "none" }, { plugin: {}, presentation: origin, source: origin, inputSeq, browserActor: { refresh: () => true } });
  return { core, run, notices, registers, owners };
}

describe("dropped host effects", () => {
  it("names a discarded change of a person's input, and only that", async () => {
    const lost = [{ setPanel: { panelJson: "{}" } }];
    const click = executor(() => false);
    await click.run(lost, 1);
    expect(click.notices).toEqual([vocabulary.text.en]);
    for (const inputSeq of [null, 2]) {
      const background = executor(() => false);
      await background.run(lost, inputSeq);
      expect(background.notices).toEqual([]);
    }
  });

  it("says nothing when the pass had already applied everything", async () => {
    const stale = executor((_owner, call) => call === 0);
    await stale.run([{ notify: { message: "" } }], 1);
    expect(stale.notices).toEqual([]);
  });

  it("says nothing when the pass itself replaced the window after its last effect changed the view", async () => {
    const stale = executor((_owner, call) => call === 0);
    await stale.run([{ setPanel: { panelJson: "{}" } }], 1);
    expect(stale.notices).toEqual([vocabulary.text.en]);
  });

  it("keeps a program's first follow-up once its document is mounted", async () => {
    const first = executor((owner) => owner.presentation.document !== null && owner.source.document !== null);
    await first.run([{ dispatchAction: { action: "analyseModel", args: null, delayMs: 0 } }], 1, ORIGIN);
    expect(first.notices).toEqual([]);
  });

  it("drops a utility switch that answers an input older than the author's last choice", async () => {
    const live = executor(() => true);
    noteAuthorUtilityV1(live.core.activeWindowIdRef, "w", 3);
    await live.run([{ setActiveUtility: { windowId: "w", utilityId: "select" } }], 1);
    expect(live.registers).toEqual([]);
    await live.run([{ setActiveUtility: { windowId: "w", utilityId: "wall" } }], 4);
    expect(live.registers).toEqual(["w:wall"]);
  });

  it("keeps a spawned response out of the focused primary registers", async () => {
    const live = executor(() => true, true);
    await live.run([{ setActiveUtility: { windowId: "w", utilityId: controlScope.utilityId } }, { setActiveTool: { toolId: controlScope.nextToolId } }], 1);
    expect(live.registers).toEqual([`other::w:${controlScope.utilityId}`]);
    expect(live.core.toolRegisters.read("other|p:a:1")).toBe(controlScope.nextToolId);
    expect(live.core.toolRegisters.read("|p:a:2")).toBeNull();
  });

  it("words the notice in en and de and reports no empty pass", () => {
    const seen: string[] = [];
    expect(reportDroppedHostEffectsV1(["requestSync"], true, "de-DE", (text) => seen.push(text))).toBe(false);
    expect(reportDroppedHostEffectsV1([{ setPanel: { panelJson: "{}" } }], true, "de-DE", (text) => seen.push(text))).toBe(true);
    expect(seen).toEqual([vocabulary.text.de]);
    expect(droppedHostEffectsNoticeTextV1("fr")).toBe(`${vocabulary.text.en} | ${vocabulary.text.de}`);
    expect(reportDroppedHostEffectsV1([], true, "en", vi.fn())).toBe(false);
  });
});
