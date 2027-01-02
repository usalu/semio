import { expect,test } from "bun:test";
import { browserPaintReceiptsFor,captureAppliedBrowserPaint } from "./bim-captured-browser-paint";
import type { PaintOwner, PaintReceipt } from "./bim-browser-paint-receipts";

const owner: PaintOwner = {
  scope:{spaceId:"site",documentId:"bim"},clientInstanceId:"client",
  verifiedSurfaceId:"surface",activationGeneration:"4",instanceId:0,
};
const mount = {session:"actor",type:"mount",sequence:1,windowId:"plan",kind:"plan",incarnation:"first"} as const;
const initial: PaintReceipt = { ...owner, kind:"browser-actor-mount-paint",mount,surface:"plan",revision:1,receipt:[1,3] };

test("the captured receipt is invalid as soon as the rendered store moves to a different revision", () => {
  const actions = {}, registry = browserPaintReceiptsFor(actions);
  let revision = 1, owns = true;
  const store = {getRevisionSnapshot: () => revision};
  const capture = () => captureAppliedBrowserPaint(registry,owner,mount,store,() => owns);
  registry.appliedPatch(initial);
  expect(capture()).toBeUndefined();
  expect(registry.confirm(initial)).toBe(true);
  const presentation = capture()!;
  expect(presentation.originalPaint).toEqual({mount,revision:1});
  expect(presentation.isCurrent()).toBe(true);
  revision++;
  expect(presentation.isCurrent()).toBe(false);
  expect(capture()).toBeUndefined();
  const updated = {...initial,revision:2,receipt:[5,8]};
  registry.appliedPatch(updated);
  expect(registry.confirm(updated)).toBe(true);
  const latest = capture()!;
  expect(latest.originalPaint.revision).toBe(2);
  expect(presentation.originalPaint.revision).toBe(1);
  owns = false;
  expect(latest.isCurrent()).toBe(false);
  expect(capture()).toBeUndefined();
  expect(browserPaintReceiptsFor({}).get(owner,mount,2)).toBeNull();
});

test("a same-revision replacement cannot update the original presentation's receipt", () => {
  const registry = browserPaintReceiptsFor({});
  const store = {getRevisionSnapshot: () => 1};
  let live = mount.incarnation as string;
  registry.appliedPatch(initial);
  expect(registry.confirm(initial)).toBe(true);
  const old = captureAppliedBrowserPaint(registry,owner,mount,store,() => live === mount.incarnation)!;
  const remount = {...mount,incarnation:"next",sequence:3};
  live = remount.incarnation;
  const replacement = {...initial,mount:remount,receipt:[1,4]};
  registry.appliedPatch(replacement);
  expect(registry.confirm(initial)).toBe(false);
  expect(registry.confirm(replacement)).toBe(true);
  expect(old.isCurrent()).toBe(false);
  expect(old.originalPaint.mount).toEqual(mount);
  expect(captureAppliedBrowserPaint(registry,owner,remount,store,() => true)!.originalPaint.mount).toEqual(remount);
});
