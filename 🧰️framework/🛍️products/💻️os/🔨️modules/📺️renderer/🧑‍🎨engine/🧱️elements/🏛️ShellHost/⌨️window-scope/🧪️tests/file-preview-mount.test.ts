import { expect, test } from "bun:test";
import equal from "fast-deep-equal/es6";
import { captureFilePreviewWindowV1, createWindowMountRegistryV1 } from "../mount.ts";
import fixture from "./pane-mounts.json";

test("the picked file preview follows the issuing window and retires once before a remount", () => {
  const { issued, focused, mounted, remaining, events, noWindow } = fixture.preview;
  const windows = createWindowMountRegistryV1();
  windows.reconcile(new Set(mounted));
  const owner = captureFilePreviewWindowV1(windows, issued, focused)!;
  const observed: string[] = [];
  const release = owner.retain(() => {
    observed.push("show:" + owner.id);
    return () => { observed.push("drop:" + owner.id); };
  });
  expect(owner.id).toBe(issued);
  windows.reconcile(new Set(remaining));
  windows.reconcile(new Set(mounted));
  expect(owner.retain(() => { throw new Error("old preview acquired its replacement window"); })).toBe(noWindow);
  release?.();
  expect(equal(observed, events)).toBe(true);
  expect(captureFilePreviewWindowV1(windows, null, focused)).toBe(noWindow);
  expect(captureFilePreviewWindowV1(windows, undefined, focused)?.id).toBe(focused);
});


test("a mount removed during publication retires the mesh and refuses the preview", () => {
  const { issued, focused, mounted, remaining, events, noWindow } = fixture.preview;
  const windows = createWindowMountRegistryV1();
  windows.reconcile(new Set(mounted));
  const owner = captureFilePreviewWindowV1(windows, issued, focused)!;
  const observed: string[] = [];
  const release = owner.retain(() => {
    observed.push("show:" + owner.id);
    windows.reconcile(new Set(remaining));
    return () => { observed.push("drop:" + owner.id); };
  });
  expect(release).toBe(noWindow);
  expect(equal(observed, events)).toBe(true);
});
