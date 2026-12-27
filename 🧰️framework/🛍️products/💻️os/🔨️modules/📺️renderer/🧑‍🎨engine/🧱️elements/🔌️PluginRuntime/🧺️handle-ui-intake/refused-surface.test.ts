import { expect, mock, test } from "bun:test";
import cases from "./rejection-cases.json" with { type: "json" };
import * as intakeModule from "../../📃️UiDocumentStore/📥️intake/🟦️.ts";
import * as dispatchModule from "../🧵️turn-dispatch/🟦️.ts";

const refused = cases.cases[0]!;
const [instanceId, panel] = [1, "framework.panel.inspection"];
const documentWindow = "model";

class FakeIntake {
  readonly failure = refused.failure;
  private acknowledged = false;
  constructor(_owner: unknown, private readonly source: { readonly index: number }) {}
  advance = () => (this.source.index === 0 ? { kind: "rejected", phase: refused.phase } : { kind: this.acknowledged ? "ready" : "pending", phase: "intake" });
  peekAcknowledgement = () => (this.source.index === 0 ? null : {});
  acceptAcknowledgement = () => (this.acknowledged = true);
  takeSurface = () => ({ view: { hash: "installed", revision: 1, root: 1 } });
  beginClose = () => {};
  terminalIsEmpty = () => true;
}
mock.module("../../📃️UiDocumentStore/📥️intake/🟦️.ts", () => ({ ...intakeModule, OwnedUiPatchIntake: FakeIntake }));
mock.module("../🧵️turn-dispatch/🟦️.ts", () => ({ ...dispatchModule, submitPluginLifecycleTurn: async (_lease: unknown, request: { entries: unknown[] }) => ({ submissions: request.entries.map(() => ({})), turns: [] }) }));

test("a refused panel patch is shown in that panel while the other surfaces of the same turn install", async () => {
  const { createRetainedUiIntake } = await import("./🟦️.ts");
  const lease = { activation: { actorId: "actor", assertActive: () => {} }, captureUiPatchAuthority: (_original: unknown, index: number) => ({ index, value: { baseRevision: 0, revision: 1, receipt: { patchSequence: 1n } } }) };
  const scope = { pluginId: "fixture", state: { disposing: false }, closingInstances: new Set(), actorIdByInstance: new Map([[instanceId, "actor"]]), lifecycleByInstance: new Map([[instanceId, lease]]), uiOwnerByInstance: new Map([[instanceId, {}]]), uiSurfaceByInstance: new Map(), uiIntakesByInstance: new Map(), uiReadsByInstance: new Map(), turnOutcomes: { push: () => {} } };
  const { acceptUiPatches, ownedUiRefreshResponse } = createRetainedUiIntake(scope as never, { requireActorId: () => "actor" } as never);
  const logged = console.error;
  console.error = () => {};
  try {
    await acceptUiPatches(instanceId, { uiPatches: [panel, documentWindow].map((surface) => ({ surface: { instance: instanceId, surface } })), original: {}, uiPatchReceipt: {} } as never);
  } finally {
    console.error = logged;
  }
  for (const locale of ["en", "de", undefined] as const) {
    const request = { windows: [{ key: documentWindow, hash: "installed" }], panels: [{ key: panel }], viewState: { locale } } as never;
    const response = await ownedUiRefreshResponse(instanceId, "actor", request, []);
    expect(response.windows).toEqual([{ key: documentWindow, hash: "installed" }]);
    const texts = (response.panels![0]!.value as { children: { component: { value?: string } }[] }).children.map((child) => child.component.value);
    expect(texts[1]).toContain(refused.rule!);
    if (locale !== "de") expect(texts[1]).toContain("cannot be shown");
    if (locale !== "en") expect(texts[1]).toContain("kann nicht angezeigt werden");
  }
});
