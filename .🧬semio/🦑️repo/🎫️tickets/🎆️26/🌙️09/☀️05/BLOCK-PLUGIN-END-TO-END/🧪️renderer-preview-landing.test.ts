import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { JSDOM } from "jsdom";
import fixture from "./renderer-preview-landing.json";

const [slotPath, targetPath, senderPath, windowPath, drawPath] = (JSON.parse(process.env.SEMIO_LANDING_STAGE_ARGS!) as string[]).map(path => resolve(path));
const { bindPendingMeshWindowV1, pendingMeshSlotV1, showPendingMeshV1, holdPendingMeshForLandingV1 } = await import(slotPath!);
const { scanPendingMeshLandingV1 } = await import(targetPath!);
const { createSignedOriginalMediaExchange } = await import(senderPath!);
const { createWindowMountRegistryV1, captureFilePreviewWindowV1, signedPickerHostWindowIdV1 } = await import(windowPath!);
const { watchWorldGlbDrawV1, recordWorldDraw } = await import(drawPath!);

const receipt = fixture.receipt;
const frontier = { revision: receipt.revision, generation: receipt.generation, incarnation: receipt.replacement.incarnation };
const replacement = { ...receipt, representation: receipt.replacement.id, incarnation: receipt.replacement.incarnation };
const loan = fixture.issued.loan;
const page = { extent: 24, offset: 0, bytes: Array.from({ length: 24 }).fill(0) };
const completed = (result: string, extra: object = {}) => ({ originalMediaReceipt: { operationId: loan.operationId, phase: "complete", result, ...extra } });
const signedComplete = { kind: "complete", loan };

test("published receipt stays opted in after preview decline and is consumed only after application", async () => {
  const timeline: unknown[] = [];
  let sent = 0;
  const exchange = createSignedOriginalMediaExchange(fixture.issued, {
    current: () => true,
    active: () => true,
    dispatch: async ({ frame }: { frame: unknown }) => { timeline.push(frame); return sent++ === 0 ? completed("pending", { preview: page }) : completed("accepted", { published: receipt }); },
    preview: async () => false,
    publish: async () => { timeline.push("published application"); return "applied"; },
    published: (value: unknown) => timeline.push(value),
  });
  await exchange.cross(signedComplete, undefined, () => true, new AbortController().signal);
  expect(timeline).toEqual([
    { phase: "complete", preview: true, published: true },
    "published application",
    { phase: "complete", published: true },
    "published application",
    receipt,
  ]);
  let applied = 0;
  const unsolicited = createSignedOriginalMediaExchange(fixture.issued, {
    current: () => true, active: () => true, dispatch: async () => completed("accepted", { published: receipt }),
    publish: async () => { applied++; return "applied"; },
  });
  await expect(unsolicited.cross(signedComplete, undefined, () => true)).rejects.toThrow("unsolicited-published-receipt");
  expect(applied).toBe(0);
});

const resolvePendingMeshLandingV1 = (receipt: typeof replacement, commit: typeof frontier, instances: typeof fixture.instances, meshes: typeof fixture.meshes) => {
  let target: typeof fixture.expected | undefined;
  scanPendingMeshLandingV1(receipt, commit, instances, meshes, (result: typeof target) => { target = result; });
  return target;
};

test("a stale or unattested World row cannot supply the source for this representation", () => {
  const resolveTarget = (revision: string, instances = fixture.instances, meshes = fixture.meshes) => resolvePendingMeshLandingV1(replacement, { ...frontier, revision }, instances, meshes);
  expect(resolveTarget(receipt.revision)).toEqual(fixture.expected);
  expect(resolveTarget(loan.baseRevision)).toBeUndefined();
  expect(resolvePendingMeshLandingV1(replacement, { ...frontier, generation: "9" }, fixture.instances, fixture.meshes)).toBeUndefined();
  expect(resolvePendingMeshLandingV1(replacement, { ...frontier, incarnation: "13" }, fixture.instances, fixture.meshes)).toBeUndefined();
  expect(resolveTarget(receipt.revision, [...fixture.instances, fixture.instances[0]!])).toBeUndefined();
  expect(resolveTarget(receipt.revision, fixture.instances, [...fixture.meshes, fixture.meshes[1]!])).toBeUndefined();
  expect(resolveTarget(receipt.revision, [{ id: replacement.representation, meshId: "absent" }])).toBeUndefined();
});

test("the originating window holds a preview until its exact clone draws or the mount retires", async () => {
  const dom = new JSDOM("<section data-meshes-json><canvas></canvas></section>");
  const viewport = dom.window.document.querySelector("section")!;
  const canvas = dom.window.document.querySelector("canvas")!;
  viewport.dataset.worldGeometryRevision = "7";
  const route = fixture.windowRoute;
  const guest = fixture.scope.window;
  const hostWindow = signedPickerHostWindowIdV1(guest, route.spawned);
  expect(hostWindow).toBe(route.host);
  expect(signedPickerHostWindowIdV1(guest, undefined)).toBe(guest);
  expect(signedPickerHostWindowIdV1(undefined, route.spawned)).toBeUndefined();
  expect(signedPickerHostWindowIdV1(route.other, route.spawned)).not.toBe(route.host);
  const owner = { ...fixture.scope, window: hostWindow, shell: {} };
  const registry = createWindowMountRegistryV1();
  registry.reconcile(new Set([owner.window, route.other]));
  const window = captureFilePreviewWindowV1(registry, owner.window, route.other)!;
  expect(window.id).toBe(route.host);
  const slot = pendingMeshSlotV1(owner);
  const picked = new File([new Uint8Array([0])], "original.brep");
  let finished = 0;
  const show = () => window.retain(() => showPendingMeshV1(owner, picked), bindPendingMeshWindowV1)!;
  const first = show();
  expect(holdPendingMeshForLandingV1(first, replacement, () => true, () => { finished++; })).toBe(true);
  expect(slot.readSnapshot().file).toBe(picked);
  const landing = slot.readSnapshot().landing;
  const exact = resolvePendingMeshLandingV1(landing.replacement, frontier, fixture.instances, fixture.meshes)!;
  const watch = watchWorldGlbDrawV1(canvas, { ...exact, surface: viewport, revision: "7", committedRevision: receipt.revision }, landing.drawn);
  const draw = (source: string) => recordWorldDraw(canvas, viewport, "7", true, exact.instance, exact.instance, exact.mesh, 3, source, receipt.revision);
  try {
    draw("/not-the-produced-mesh.glb");
    await Promise.resolve();
    expect(slot.read()).toBe(picked);

    const second = show();
    draw(exact.source);
    await Promise.resolve();
    expect(slot.read()).toBe(picked);
    expect(finished).toBe(1);
    expect(holdPendingMeshForLandingV1(second, replacement, () => true, () => { finished++; })).toBe(true);
    const stop = watchWorldGlbDrawV1(canvas, { ...exact, surface: viewport, revision: "7", committedRevision: receipt.revision }, slot.readSnapshot().landing.drawn);
    draw(exact.source);
    expect(slot.read()).toBe(picked);
    await Promise.resolve();
    expect(slot.read()).toBeNull();
    stop();
    expect(finished).toBe(2);

    const third = show();
    expect(holdPendingMeshForLandingV1(third, replacement, () => true, () => { finished++; })).toBe(true);
    registry.reconcile(new Set([route.other]));
    expect(slot.read()).toBeNull();
    expect(finished).toBe(3);
    registry.reconcile(new Set([owner.window, route.other]));
    expect(window.retain(() => showPendingMeshV1(owner, picked), bindPendingMeshWindowV1)).toBeNull();
  } finally { watch(); registry.reconcile(new Set()); dom.window.close(); }
});

test("large roster scans yield and reject a late duplicate or a retired owner", () => {
  const size = fixture.scan.unrelated;
  const instances = [...fixture.instances, ...Array.from({ length: size }, (_, i) => ({ id: "in:" + i, meshId: "m:" + i }))];
  const meshes = [...fixture.meshes, ...Array.from({ length: size }, (_, i) => ({ id: "m:" + i, url: "/unrelated.glb" }))];
  const run = (rows: typeof meshes, cancel: boolean) => {
    const queue: (() => void)[] = [];
    const results: unknown[] = [];
    let cancelled = 0;
    const stop = scanPendingMeshLandingV1(replacement, frontier, instances, rows, (result: unknown) => results.push(result), (callback: () => void) => {
      queue.push(callback);
      return () => { cancelled++; };
    });
    expect(queue).toHaveLength(1);
    expect(results).toHaveLength(0);
    if (cancel) stop();
    let continuations = 0;
    while (queue.length) {
      queue.shift()!();
      continuations++;
      expect(continuations).toBeLessThan(20);
    }
    return { continuations, cancelled, results };
  };
  expect(run(meshes, false)).toEqual({ continuations: fixture.scan.continuations, cancelled: 0, results: [fixture.expected] });
  expect(run([...meshes, fixture.meshes[1]!], false)).toEqual({ continuations: fixture.scan.continuations, cancelled: 0, results: [undefined] });
  expect(run(meshes, true)).toEqual({ continuations: 1, cancelled: 1, results: [] });
});
