/** 🪪️ A delayed shell input must validate its captured owner before side effects. */
import { beforeEach, expect, it, vi } from "vitest";

const calls = vi.hoisted(() => ({ undo: vi.fn(), export: vi.fn() }));
vi.mock("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts", async (load) => {
  const actual = await load<typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts")>();
  return { ...actual, routeRemoteUndo: (args: any) => args.action.action === "undo" ? (calls.undo(args.targetSession), args.applied()) : undefined };
});
vi.mock("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️program-invocation/🟦️.ts", async (load) => {
  const actual = await load<typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️program-invocation/🟦️.ts")>();
  return { ...actual, withDeclaredCommandAddressV1: (action: unknown) => action, shellPerformsDocumentTransferV1: (action: any) => action.action === "exportArtifactDocument", shellPerformsNaturalFileTransferV1: () => false };
});
import { runShellInput } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts";

beforeEach(() => { calls.undo.mockReset(); calls.export.mockReset(); });
const session = (instanceId: number) => ({ pluginId: "raster", instanceId, app: { id: "paint", controllerId: "raster" }, viewState: {} });
const input = (verb: string, owner: ReturnType<typeof session>, target: ReturnType<typeof session>) => ({
  requested: { controllerId: "raster", action: verb }, session: target, requiredOperationOwner: { session: owner },
  hostMode: false, panel: null, loadedPlugins: [], activeWindowIdRef: { current: "paint" }, spawnedIdsRef: { current: [] },
  core: { contributorInstancesRef: { current: new Map() }, documentTransferRef: { current: { exportDocumentArchive: calls.export } } },
  entry: { provenance: { origin: "system", inputSeq: 1, windowId: "paint" } },
  captureDialogOrigin: () => ({}), isCurrentDialogOrigin: () => true, captureEffectOwner: (value: unknown) => ({ session: value }), isCurrentEffectOwner: () => true,
  tutorialPlayingRef: { current: false }, tutorialDrivenRef: { current: { active: false } }, tutorialRecordingRef: { current: false },
  completeIntroductionInteraction: () => {}, directBrowserActorForSession: () => null,
  applied: () => ({ kind: "applied" }), refuse: (reason: string) => ({ kind: "refused", reason }),
} as any);

it.each(["undo", "exportArtifactDocument"])("refuses delayed %s before it reaches the replacement instance", async verb => {
  const result = await runShellInput(input(verb, session(1), session(2)));
  expect(result).toMatchObject({ kind: "refused", reason: "owner-mismatch" });
  expect(calls.undo).not.toHaveBeenCalled();
  expect(calls.export).not.toHaveBeenCalled();
});

it.each(["undo", "exportArtifactDocument"])("allows %s while its captured owner remains current", async verb => {
  const current = session(1);
  const result = await runShellInput(input(verb, current, current));
  expect(result).toMatchObject({ kind: "applied" });
  expect(verb === "undo" ? calls.undo : calls.export).toHaveBeenCalledOnce();
});

it("check in requests a prompt owned by the originating document and preserves supplied messages", async () => {
  const original = session(1), route = vi.fn();
  let current = true;
  const args = input("submit", original, original);
  args.requested = { controllerId: "framework.checkin", action: "submit" };
  args.dispatchCheckpointRef = { current: route };
  args.isCurrentEffectOwner = () => current;
  expect(await runShellInput(args)).toMatchObject({ kind: "applied" });
  expect(route).toHaveBeenCalledOnce();
  const [message, isCurrent] = route.mock.calls[0]!;
  expect(message).toBeNull();
  expect(isCurrent()).toBe(true);
  current = false;
  expect(isCurrent()).toBe(false);
  current = true;
  args.requested = { controllerId: "framework.checkin", action: "submit", args: { message: " named " } };
  await runShellInput(args);
  expect(route.mock.calls[1]).toEqual(["named"]);
});
