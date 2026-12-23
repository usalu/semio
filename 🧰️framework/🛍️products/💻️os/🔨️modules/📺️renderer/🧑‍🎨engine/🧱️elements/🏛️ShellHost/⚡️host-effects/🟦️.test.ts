import { expect, test } from "bun:test";
import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { encodePackValue } from "@semio-tech/framework/packs";
const { useApplyHostEffects } = await import("./🟦️.ts");
const { useRequestServiceOperationState } = await import("../🛫️spawned-session/🟢️request-service-operation/🟦️.ts");
function fixture(sealed: boolean) {
  const notices: string[] = [];
  const ref = { current: async () => {} };
  const core: any = { applyHostEffectsRef: ref, contributorInstancesRef: { current: new Map() }, sealedInstancesRef: { current: { sealed: () => sealed } }, dropForSealedInstance: () => sealed, isCurrentEffectOwner: () => true, uiLocaleRef: { current: "en" }, showTransientNoticeRef: { current: (message: string) => notices.push(message) }, dispatch: () => {}, shellStateRef: { current: { pluginRuntime: { session: null } } }, sessionRef: { current: null }, spawnedAppsRef: { current: [] } };
  renderToString(createElement(() => { useApplyHostEffects(core); return null; }));
  const session: any = { pluginId: "p", instanceId: "i", viewState: {}, app: { windowKinds: [] } };
  const owner: any = { plugin: {}, presentation: {}, browserActor: { refresh: () => true } };
  return { core, session, owner, notices };
}
test("the actual executor proves an observed notification and refuses a sealed owner", async () => {
  const live = fixture(false); let result = "unavailable";
  await live.core.applyHostEffectsRef.current([{ notify: { message: "done" } }], live.session, { kind: "none" }, live.owner, undefined, (value: string) => { result = value; });
  expect(live.notices).toEqual(["done"]); expect(result).toBe("applied");
  const sealed = fixture(true); result = "unavailable";
  await sealed.core.applyHostEffectsRef.current([{ notify: { message: "lost" } }], sealed.session, { kind: "none" }, sealed.owner, undefined, (value: string) => { result = value; });
  expect(sealed.notices).toEqual([]); expect(result).toBe("unavailable");
});
test("a deferred effect cannot claim completion", async () => {
  const live = fixture(false); let result = "unavailable";
  await live.core.applyHostEffectsRef.current([{ setPanel: { panelJson: "{}" } }], live.session, { kind: "none" }, live.owner, undefined, (value: string) => { result = value; });
  expect(result).toBe("unavailable");
});

test("the actual executor observes refresh scheduling for a mutated actor", async () => {
  const live = fixture(false); let result = "unavailable", scheduled = 0;
  live.owner.browserActor.refresh = () => { scheduled++; return true; };
  await live.core.applyHostEffectsRef.current([], live.session, { kind: "full" }, live.owner, undefined, (value: string) => { result = value; });
  expect(scheduled).toBe(1); expect(result).toBe("applied");
  live.owner.browserActor.refresh = () => false; result = "unavailable";
  await live.core.applyHostEffectsRef.current([], live.session, { kind: "full" }, live.owner, undefined, (value: string) => { result = value; });
  expect(result).toBe("unavailable");
});

test("a mutating signed result is applied only when its view update is scheduled", async () => {
  const live = fixture(false); live.core.shellStateRef.current.pluginRuntime.session = live.session;
  let scheduled = 0; live.owner.browserActor.refresh = () => { scheduled++; return true; };
  let publisher: any;
  renderToString(createElement(() => { publisher = useRequestServiceOperationState({ core: live.core, shellStateRef: live.core.shellStateRef, applyHistoryPatch: () => true } as any).publishBrowserActorResult; return null; }));
  const actor = { entry: { session: live.session }, current: () => true, retained: { actions: { watchClaimedDownload: () => {} } } };
  const result = { outcome: "guest-applied", mutationCount: 1, hostEffects: [], historyPatches: [] };
  expect(await publisher(actor, result, live.owner)).toBe("applied"); expect(scheduled).toBe(1);
  live.owner.browserActor.refresh = () => false;
  expect(await publisher(actor, result, live.owner)).toBe("unavailable");
});

test("a refused history patch prevents an applied publication", async () => {
  const live = fixture(false); live.core.shellStateRef.current.pluginRuntime.session = live.session;
  let accept = false, calls = 0, publisher: any;
  renderToString(createElement(() => { publisher = useRequestServiceOperationState({ core: live.core, shellStateRef: live.core.shellStateRef, applyHistoryPatch: () => { calls++; return accept; } } as any).publishBrowserActorResult; return null; }));
  const actor = { entry: { session: live.session }, current: () => true, retained: { actions: { watchClaimedDownload: () => {} } } };
  const result = { outcome: "guest-applied", mutationCount: 0, hostEffects: [], historyPatches: [Array.from(encodePackValue({ upserts: [] }))] };
  expect(await publisher(actor, result, live.owner)).toBe("unavailable");
  accept = true; expect(await publisher(actor, result, live.owner)).toBe("applied"); expect(calls).toBe(2);
});
