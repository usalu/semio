import {describe, expect, it, vi} from "vitest";
import {encodeDocumentArchiveBytes, type AppDocumentIdentity, type MediaExportHandle, type MediaExportStatus} from "@semio-tech/framework/wire-contracts";
import {savedPictureV1} from "../../../🖼️thumbnail/🌐️browser/saved-picture.ts";
import {createDocumentPictureTrackerV1} from "../../../🖼️thumbnail/🌐️browser/🟦️.ts";
import {THUMBNAIL_POLICY_V1} from "../../../🖼️thumbnail/🟦️.ts";
import {createBrowserStoreV1, memoryRecordStoreV1} from "../../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import law from "../../🧫️fixtures/🖼️thumbnail/saved-picture.json" with {type:"json"};

const painted = vi.hoisted(() => ({widths: [] as string[], bytes: new Uint8Array([0x89, 0x50, 0x4e, 0x47])}));
vi.mock("../../../🖼️thumbnail/🎨️paint/🟦️.ts", () => ({
  paintPictureV1: async (source: {bytes: Uint8Array}) => {
    const xml = new DOMParser().parseFromString(new TextDecoder().decode(source.bytes), "image/svg+xml");
    painted.widths.push(xml.querySelector("rect")?.getAttribute("width") ?? "");
    return painted.bytes;
  },
}));

const picture = {port: law.port, mediaType: "image/svg+xml"} as const;
const archive = (index: number) => encodeDocumentArchiveBytes({parent_pack: law.pack, parent_spr: law.history[index]!, members: []});
const authority: MediaExportHandle = {app_instance_id: law.detached, parent_document_id: law.artifact, base_revision: 19n, operation_id: 2n, generation: 1n};
const setup = (signal = new AbortController().signal) => {
  let version = -1;
  const getBytes = () => new TextEncoder().encode(law.drawings[version]!);
  const handle = {
    exportAppMedia: vi.fn(async () => ({data: getBytes()})),
    createApp: vi.fn(async (_app: string) => law.detached),
    destroyApp: vi.fn(async (_instance: number) => {}),
    loadAppDocumentArchive: vi.fn(async (_instance: number, saved: Parameters<typeof encodeDocumentArchiveBytes>[0]) => {
      expect([...saved.parent_pack]).toEqual(law.pack);
      version = law.history.findIndex(history => JSON.stringify(history) === JSON.stringify([...saved.parent_spr]));
      expect(version).toBeGreaterThanOrEqual(0);
    }),
    readAppDocumentIdentity: vi.fn(async (instance: number): Promise<AppDocumentIdentity> => ({app_instance_id: instance, parent_document_id: law.artifact, base_revision: instance === law.visible ? 29n : authority.base_revision})),
    submitMediaExport: vi.fn(async (_instance: number, _port: string, _document: string, _revision: bigint) => authority),
    pollMediaExport: vi.fn(async (): Promise<MediaExportStatus> => ({handle: authority, state: "complete", applied_progress: 1n, checkpoint_available: false, mime_type: picture.mediaType, total_bytes: BigInt(getBytes().length), detail: "", descriptor: [1]})),
    takeMediaExportChunk: vi.fn(async () => ({handle: authority, data: getBytes(), terminal: true})),
    cancelMediaExport: vi.fn(async (_instance: number, _handle: MediaExportHandle) => {}),
  };
  const run = (saved = archive(0)) => savedPictureV1({handle, appId: law.app, instanceId: law.visible, picture, saved, signal});
  return {handle, run, show: (index: number) => { version = index; }};
};

describe("savedPictureV1", () => {
  it("draws each saved history through its detached instance", async () => {
    const {handle, run} = setup();
    for (const [index, drawing] of law.drawings.entries()) {
      const actual = await run(archive(index));
      expect(new TextDecoder().decode(actual!)).toBe(drawing);
      const xml = new DOMParser().parseFromString(new TextDecoder().decode(actual!), "image/svg+xml");
      expect(xml.documentElement.namespaceURI).toBe("http://www.w3.org/2000/svg");
    }
    expect(handle.loadAppDocumentArchive.mock.calls.map(([instance]) => instance)).toEqual([law.detached, law.detached]);
    expect(handle.submitMediaExport.mock.calls).toEqual([
      [law.detached, law.port, law.artifact, authority.base_revision],
      [law.detached, law.port, law.artifact, authority.base_revision],
    ]);
    expect(handle.destroyApp.mock.calls).toEqual([[law.detached], [law.detached]]);
  });

  it("refuses a restored document with a different native identity", async () => {
    const {handle, run} = setup();
    handle.readAppDocumentIdentity.mockImplementation(async instance => ({
      app_instance_id: instance, parent_document_id: instance === law.visible ? law.artifact : "different-artifact", base_revision: authority.base_revision,
    }));
    await expect(run()).rejects.toThrow("thumbnail.document-owner");
    expect(handle.submitMediaExport).not.toHaveBeenCalled();
    expect(handle.destroyApp).toHaveBeenCalledExactlyOnceWith(law.detached);
  });

  it("cancels the owned export and destroys the detached instance after a switch", async () => {
    const stop = new AbortController();
    const {handle, run} = setup(stop.signal);
    handle.pollMediaExport.mockImplementationOnce(async () => {
      stop.abort();
      return {handle: authority, state: "running", applied_progress: 1n, checkpoint_available: false, mime_type: "", total_bytes: 0n, detail: "", descriptor: []};
    });
    expect(await run()).toBeNull();
    expect(handle.cancelMediaExport).toHaveBeenCalledExactlyOnceWith(law.detached, authority);
    expect(handle.takeMediaExportChunk).not.toHaveBeenCalled();
    expect(handle.destroyApp).toHaveBeenCalledExactlyOnceWith(law.detached);
  });

  it("cancels an oversized picture before requesting any bytes", async () => {
    const {handle, run} = setup();
    handle.pollMediaExport.mockResolvedValueOnce({
      handle: authority, state: "complete", applied_progress: 1n, checkpoint_available: false, mime_type: picture.mediaType,
      total_bytes: BigInt(THUMBNAIL_POLICY_V1.maximumSourceBytes) + 1n, detail: "", descriptor: [1],
    });
    handle.takeMediaExportChunk.mockResolvedValueOnce({handle: authority, data: Uint8Array.of(1), terminal: false});
    expect(await run()).toBeNull();
    expect(handle.takeMediaExportChunk).not.toHaveBeenCalled();
    expect(handle.cancelMediaExport).toHaveBeenCalledExactlyOnceWith(law.detached, authority);
    expect(handle.destroyApp).toHaveBeenCalledExactlyOnceWith(law.detached);
  });

  it("opens no detached instance for an invalid archive envelope", async () => {
    const {handle, run} = setup();
    await expect(run(Uint8Array.of(0))).rejects.toThrow("document archive");
    expect(handle.createApp).not.toHaveBeenCalled();
  });
});

it("publishes the picture of the saved archive through the active document tracker", async () => {
  vi.useFakeTimers();
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const id = "library-key";
  const {handle, show} = setup();show(1);
  const track = createDocumentPictureTrackerV1({snapshot: () => ({activeId: id}),captureRevision:async () => () => true}, async () => store);
  try {
    await store.create(id, law.artifact);
    await store.write(id, archive(1), null);
    const app = {id: law.app, io: {ports: [{id: law.port, direction: "out", mediaType: {class: "twoD", form: "vector"}}]}};
    track(id, {handle, app, instanceId: law.visible} as never);
    await vi.advanceTimersByTimeAsync(0);
    await vi.advanceTimersByTimeAsync(THUMBNAIL_POLICY_V1.settleMilliseconds);
    expect(Array.from((await store.thumbnail(id))?.bytes ?? [])).toEqual(Array.from(painted.bytes));
    expect(painted.widths).toEqual(["30"]);
    expect(handle.exportAppMedia).toHaveBeenCalledTimes(1);
    expect(handle.createApp).not.toHaveBeenCalled();
  } finally {
    track(id, null);
    store.close();
    vi.useRealTimers();
  }
});

it("reuses the exact stored thumbnail on reload and renders the next saved revision once", async () => {
  vi.useFakeTimers();
  const records = memoryRecordStoreV1();
  const id = "thumbnail-reload";
  const app = {id: law.app, io: {ports: [{id: law.port, direction: "out", mediaType: {class: "twoD", form: "vector"} }]}};
  let store = await createBrowserStoreV1(records);
  const open = (handle: ReturnType<typeof setup>["handle"]) => {
    const track = createDocumentPictureTrackerV1({snapshot: () => ({activeId: id}),captureRevision:async () => () => true}, async () => store);
    track(id, {handle, app, instanceId: law.visible} as never);
    return () => track(id, null);
  };
  const settle = async () => {
    await vi.advanceTimersByTimeAsync(0);
    await vi.advanceTimersByTimeAsync(THUMBNAIL_POLICY_V1.settleMilliseconds);
  };
  let stop: (() => void) | undefined;
  try {
    const first = setup();first.show(0);
    await store.create(id, law.artifact);
    await store.write(id, archive(0), null);
    stop = open(first.handle);
    await settle();
    expect(first.handle.exportAppMedia).toHaveBeenCalledTimes(1);
    await store.write(id, archive(0), 1);await settle();
    expect(first.handle.exportAppMedia).toHaveBeenCalledTimes(1);
    stop();
    store.close();

    store = await createBrowserStoreV1(records);
    const reopened = setup();reopened.show(0);
    stop = open(reopened.handle);
    await settle();
    expect(Array.from((await store.thumbnail(id))?.bytes ?? [])).toEqual(Array.from(painted.bytes));
    expect(reopened.handle.exportAppMedia).not.toHaveBeenCalled();

    reopened.show(1);await store.write(id, archive(1), 1);
    await settle();
    expect(reopened.handle.exportAppMedia).toHaveBeenCalledTimes(1);
    expect(painted.widths.at(-1)).toBe("30");
  } finally {
    stop?.();
    store.close();
    vi.useRealTimers();
  }
});

it("never stores an old export after a newer saved head takes ownership", async () => {
  vi.useFakeTimers();
  const store = await createBrowserStoreV1(memoryRecordStoreV1()), id = "changing-preview";
  const pending = Promise.withResolvers<{data: Uint8Array}>(), source = setup();source.show(0);
  source.handle.exportAppMedia.mockImplementationOnce(() => pending.promise);
  const keep = vi.fn(store.setThumbnailForHead);let generation = 0;
  const track = createDocumentPictureTrackerV1({snapshot: () => ({activeId: id}),captureRevision:async () => { const captured = generation;return () => generation === captured; }}, async () => ({...store,setThumbnailForHead:keep}));
  const app = {id: law.app, io: {ports: [{id: law.port, direction: "out", mediaType: {class: "twoD", form: "vector"}}]}};
  try {
    await store.create(id, law.artifact);await store.write(id, archive(0), null);
    track(id, {handle:source.handle,app,instanceId:law.visible} as never);
    await vi.advanceTimersByTimeAsync(0);await vi.advanceTimersByTimeAsync(THUMBNAIL_POLICY_V1.settleMilliseconds);
    expect(source.handle.exportAppMedia).toHaveBeenCalledTimes(1);
    generation++;source.show(1);await store.write(id, archive(1), 1);
    pending.resolve({data:new TextEncoder().encode(law.drawings[0]!)});
    await vi.advanceTimersByTimeAsync(0);await vi.advanceTimersByTimeAsync(THUMBNAIL_POLICY_V1.settleMilliseconds);
    expect(keep.mock.calls.map(([,head]) => head.revision)).toEqual([2]);
    expect((await store.thumbnail(id))?.revision).toBe(2);
  } finally { track(id,null);store.close();vi.useRealTimers(); }
});
