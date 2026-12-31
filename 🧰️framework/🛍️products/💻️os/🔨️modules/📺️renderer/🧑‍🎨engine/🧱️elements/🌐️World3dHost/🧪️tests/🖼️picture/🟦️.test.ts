/** 🖼️ Picture requests, their pixel size and the surface left as it was after drawing one. */
import { expect, test } from "bun:test";
import { Color, Group, PerspectiveCamera, Scene, Vector2 } from "three";
import { PENDING_WORLD_MESH } from "../../../🛠️ShellHelpers/🧊️pending-mesh/🟦️.ts";
import pendingFixture from "../../🧊️pending-mesh/🧪️tests/scene.json";
import { parseWorldPictureRequest, renderWorldPicture, startWorldPictureDelivery, type WorldPictureStatus, worldPageColor, worldPictureSize } from "../../🖼️picture/🟦️.ts";

test("requests are read and their file names made safe", () => {
  expect(parseWorldPictureRequest({ pictureRequest: { id: 3, width: 640.4, transparent: true, filename: "a/b:c.PNG" } })).toEqual({ id: "3", width: 640, height: null, transparent: true, filename: "a-b-c.png" });
  for (const environment of [null, {}, { pictureRequest: {} }, { pictureRequest: { id: "" } }]) expect(parseWorldPictureRequest(environment)).toBeNull();
});

test("a missing side follows the view and the limit keeps the aspect", () => {
  expect(worldPictureSize({ width: null, height: null }, 800, 400)).toEqual([800, 400]);
  expect(worldPictureSize({ width: null, height: 1000 }, 800, 400)).toEqual([2000, 1000]);
  expect(worldPictureSize({ width: 20000, height: 10000 }, 1, 1, 4096)).toEqual([4096, 2048]);
});

test("one frame at the chosen size without background, then everything as before", async () => {
  const scene = new Scene();
  scene.background = new Color("red");
  const committed = new Group();
  committed.name = "committed";
  const pending = new Group();
  pending.name = "pending";
  pending.userData[PENDING_WORLD_MESH] = true;
  scene.add(committed, pending);
  const rendered: string[][] = [];
  const camera = new PerspectiveCamera(50, 2);
  const before = camera.projectionMatrix.clone();
  const frames: unknown[] = [];
  let size = new Vector2(800, 400);
  let ratio = 2;
  let clear = 1;
  const gl = {
    domElement: { toBlob: (done: (blob: Blob) => void) => done(new Blob(["png"])) },
    capabilities: { maxTextureSize: 4096 },
    getPixelRatio: () => ratio,
    setPixelRatio: (next: number) => void (ratio = next),
    getSize: (out: Vector2) => out.copy(size),
    setSize: (width: number, height: number) => void (size = new Vector2(width, height)),
    getClearAlpha: () => clear,
    setClearAlpha: (next: number) => void (clear = next),
    render: () => {
      frames.push([size.x, size.y, ratio, clear, scene.background, camera.aspect]);
      const visible: string[] = [];
      scene.traverseVisible(object => { if (object.name) visible.push(object.name); });
      rendered.push(visible);
    },
  };
  const blob = await renderWorldPicture({ gl: gl as never, scene: scene as never, camera, invalidate: () => {} }, { id: "1", width: 300, height: 300, transparent: true, filename: "view.png" });
  expect(blob.size).toBe(3);
  expect(frames[0]).toEqual([300, 300, 1, 0, null, 1]);
  expect(frames[1]).toEqual([800, 400, 2, 1, scene.background, 2]);
  expect(camera.projectionMatrix.elements).toEqual(before.elements);
  expect(rendered).toEqual(pendingFixture.renderedFrames);
});

test("an opaque picture of a surface without background is laid over the page colour", async () => {
  const scene = new Scene();
  const frame = { toBlob: (done: (blob: Blob) => void) => done(new Blob(["frame"])) };
  const gl = { domElement: frame, capabilities: { maxTextureSize: 4096 }, getPixelRatio: () => 1, setPixelRatio: () => {}, getSize: (out: Vector2) => out.set(40, 20), setSize: () => {}, getClearAlpha: () => 0, setClearAlpha: () => {}, render: () => {} };
  const view = { gl: gl as never, scene: scene as never, camera: new PerspectiveCamera(), invalidate: () => {} };
  const request = { id: "1", width: null, height: null, filename: "view.png" };
  const flattened: number[][] = [];
  const flatten = (_frame: unknown, width: number, height: number) => ({ toBlob: (done: (blob: Blob | null) => void) => (flattened.push([width, height]), done(new Blob(["over-page"]))) });
  expect((await renderWorldPicture(view, { ...request, transparent: false }, flatten)).size).toBe(9);
  expect((await renderWorldPicture(view, { ...request, transparent: true }, flatten)).size).toBe(5);
  scene.background = new Color("red");
  expect((await renderWorldPicture(view, { ...request, transparent: false }, flatten)).size).toBe(5);
  expect(flattened).toEqual([[40, 20]]);
});

test("the page colour is the first painted background upwards", () => {
  const colors = ["rgba(0, 0, 0, 0)", "transparent", "oklch(0.2 0 0)"];
  const chain = colors.reduceRight<{ parentElement: unknown; color: string } | null>((parentElement, color) => ({ parentElement, color }), null);
  expect(worldPageColor(chain as never, (at) => (at as unknown as { color: string }).color)).toBe("oklch(0.2 0 0)");
  expect(worldPageColor(null)).toBe("#ffffff");
});

test("picture delivery starts after scheduling and the active request saves once", async () => {
  const blob = new Blob(["png"]);
  let draw: (() => void) | undefined;
  const events: string[] = [];
  startWorldPictureDelivery({
    schedule: (run) => { draw = run; return () => { draw = undefined; }; },
    render: async () => { events.push("render"); return blob; },
    save: (picture) => { expect(picture).toBe(blob); events.push("save"); },
    onStatus: (status) => events.push(status ? "loading" : "done"),
  });
  expect(events).toEqual(["loading"]);
  draw?.();
  await Promise.resolve();
  await Promise.resolve();
  expect(events).toEqual(["loading", "render", "save", "done"]);
});

test("cancelled picture delivery never saves the encoded frame", async () => {
  let draw: (() => void) | undefined;
  let finish: ((blob: Blob) => void) | undefined;
  let cancel: (() => void) | undefined;
  let saved = 0;
  let removed = 0;
  startWorldPictureDelivery({
    schedule: (run) => { draw = run; return () => { draw = undefined; }; },
    render: () => new Promise<Blob>((resolve) => { finish = resolve; }),
    save: () => { saved += 1; },
    onStatus: (status) => { if (status) cancel = status.cancel; else removed += 1; },
  });
  draw?.();
  cancel?.();
  finish?.(new Blob(["png"]));
  await Promise.resolve();
  await Promise.resolve();
  expect([saved, removed]).toEqual([0, 1]);
});

test("a failed picture can be dismissed without starting another capture", async () => {
  let draw: (() => void) | undefined;
  const states: (WorldPictureStatus | null)[] = [];
  startWorldPictureDelivery({
    schedule: (run) => { draw = run; return () => { draw = undefined; }; },
    render: async () => { throw new Error("encoding failed"); },
    save: () => { throw new Error("failed picture reached the download"); },
    onStatus: (status) => states.push(status),
  });
  draw?.();
  await Promise.resolve();
  await Promise.resolve();
  await Promise.resolve();
  expect(states.map((state) => state?.error)).toEqual([false, true]);
  states[1]?.cancel();
  expect(states[2]).toBeNull();
});
