import Ajv2020 from "ajv/dist/2020.js";
import { describe, expect, it } from "vitest";
import { windowLayoutWindowIdsV1 } from "@semio-tech/framework";
import schema from "../../⚡️host-effects/🪟️open-window-effect/🔣️.schema.json";
import { applyOpenWindowEffect } from "../../⚡️host-effects/🪟️open-window-effect/🟦️.ts";
import { resolveFrameworkLayoutSeed } from "../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import fixture from "../🧫️fixtures/🪟️open-window/🔣️.json";

const validParams = new Ajv2020({ strict: false }).compile(schema);
const windowKinds = fixture.windowKinds.map((id) => ({ id, label: id, bodyKey: `body.${id}` }));
const app = { id: "editor", controllerId: "editor", windowKinds, namedLayouts: [], defaultLayout: undefined, modes: [{ id: "edit" }], defaultModeId: "edit" };
const session = { pluginId: "bim", instanceId: 7, app, viewState: { activeModeId: "edit" } };

async function run(test: (typeof fixture.cases)[number]) {
  let layout = resolveFrameworkLayoutSeed(undefined, test.open.map((id) => ({ id, label: id })), {}, "semio", "en").modeLayout;
  let active = test.active;
  const noted: string[] = [];
  const notices: string[] = [];
  const dispatched: { action: string; args: unknown }[] = [];
  const state = { layout: { shellLayout: layout }, uiPrefs: { uiLayout: "desktop" }, windowUi: { appLabelsOverlay: {} } };
  const core = {
    scope: { rootRef: { current: null } },
    hostMode: false,
    panel: undefined,
    sessionRef: { current: session },
    shellStateRef: { current: state },
    uiLocaleRef: { current: "en" },
    uiTerminologyRef: { current: "semio" },
    measuredDevice: "desktop",
    loadedPlugins: [],
    spawnedWorkspacesRef: { current: {} },
    extraWindowInstancesRef: { current: test.extra },
    activeWindowIdRef: { current: active },
    showTransientNoticeRef: { current: (_text: string, _severity: string, code: string) => notices.push(code) },
    dispatch: (message: { type: string; value: unknown }) => {
      if (message.type === "SET_SHELL_LAYOUT") layout = (message.value as (current: typeof layout) => typeof layout)(layout);
      if (message.type === "SET_ACTIVE_WINDOW_ID") active = message.value as string;
    },
    noteShellCommand: async (_id: string, _label: unknown, detail: { instanceId: string }) => {
      noted.push(detail.instanceId);
      return null;
    },
    isCurrentEffectOwner: () => true,
    sessionWorkRef: { current: { begin: () => () => {} } },
    resolvedTargetViewState: () => ({ activeModeId: "edit", windowInstances: fixture.windowKinds.map((id) => ({ id, windowKindId: id })).concat(test.extra) }),
    documentLoadGateRef: { current: { loading: () => false } },
    loadedPluginsRef: {
      current: [{ handle: { pluginId: "bim", handleAction: async (_instance: number, invocation: string) => {
        const { address, arguments: args } = JSON.parse(invocation) as { address: { actionId: string }; arguments: unknown };
        dispatched.push({ action: address.actionId, args });
        return { requestedEffects: [] };
      } } }],
    },
  };
  for (const [index, effect] of test.effects.entries()) {
    expect(validParams(effect.params)).toBe(true);
    applyOpenWindowEffect({ core: core as never, effect: { openWindow: { req: index, kind: effect.kind, params: effect.params } }, baseSession: session as never, applyDeferredResponse: async () => {}, effectOwner: { inputSeq: null } as never });
  }
  await new Promise((resolve) => setTimeout(resolve, 20));
  return { windows: [...windowLayoutWindowIdsV1(layout)], active, noted, notices, dispatched };
}

describe("openWindow", () => {
  for (const test of fixture.cases) it(test.name, async () => expect(await run(test)).toEqual(test.expected));
  it("schema refuses params the host would not honour", () => {
    for (const params of fixture.invalidParams) expect(validParams(params)).toBe(false);
  });
});
