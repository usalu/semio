import { Blob, File } from "node:buffer";
import { afterEach, describe, expect, it, vi } from "vitest";
import { IMPORT_CHUNK_BYTES } from "@semio-tech/framework";
import { importOpenedFilesV1, trackImportPickControlsV1, declaredVideoImportV1, importPickedVideosV1, mediaImportNoticeTextV1, runMediaFramesV1, type MediaImportNoticeV1, type RequestMediaFramesArgs } from "../🟦️.ts";
import cases from "./🔣️.json";
import selection from "./📸️staged-selection.json";
import { MEDIA_IMPORT_STAGED_MAXIMUM_BYTES, MEDIA_IMPORT_STAGED_MAXIMUM_FILE_BYTES, stagedImportSelectionV1 } from "../🟦️.ts";
import phone from "../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📱️phone-video/🔣️.json";

const hevc = phone.clips[0]!;
const clip = () => new Blob([Buffer.from(hevc.base64, "base64")], { type: "video/quicktime" }) as unknown as globalThis.Blob;
const times = hevc.samples.map((sample) => (sample.presentationTicks * 1000) / hevc.timescale).sort((left, right) => left - right);
const effect: RequestMediaFramesArgs = { frameAction: "frame", doneAction: "done", fallbackAction: "fallback", sampleStride: 5, maxFrames: 200, maxLongEdgePx: 0, fpsHint: 0 };
const app = { actions: [{ id: "importAbort" }] } as unknown as Parameters<typeof runMediaFramesV1>[3];

function installBrowser(webCodecs: string, element: string, dataUrl = "data:image/jpeg;base64,AA==") {
  const element_ = () => {
    let listeners: Record<string, () => void> = {};
    const seeks: number[] = [];
    return {
      seeks,
      readyState: element === "plays" ? 1 : 0,
      duration: 1.22,
      videoWidth: 160,
      videoHeight: 120,
      addEventListener(type: string, listener: () => void) {
        listeners[type] = listener;
        if (element === "refuses" && type === "error") queueMicrotask(listener);
      },
      removeEventListener(type: string) {
        delete listeners[type];
      },
      removeAttribute() {},
      load() {},
      set currentTime(value: number) {
        seeks.push(value);
        queueMicrotask(() => listeners.seeked?.());
      },
    };
  };
  vi.stubGlobal("document", { createElement: () => ({ width: 0, height: 0, getContext: () => ({ drawImage() {} }), toDataURL: () => dataUrl }) });
  vi.stubGlobal("URL", { createObjectURL: () => "blob:clip", revokeObjectURL: () => {} });
  const decoded: number[] = [];
  class Decoder {
    static isConfigSupported = async () => ({ supported: webCodecs === "supported" });
    state = "configured";
    queued: number[] = [];
    constructor(private readonly init: { output: (frame: unknown) => void }) {}
    configure() {}
    decode(chunk: { timestamp: number }) {
      this.queued.push(chunk.timestamp);
    }
    async flush() {
      for (const timestamp of this.queued.splice(0).sort((left, right) => left - right)) {
        decoded.push(timestamp);
        this.init.output({ timestamp, codedWidth: 160, codedHeight: 120, close() {} });
      }
    }
    close() {
      this.state = "closed";
    }
  }
  vi.stubGlobal("window", webCodecs === "absent" ? {} : { VideoDecoder: Decoder, EncodedVideoChunk: class { constructor(init: object) { Object.assign(this, init); } } });
  const video = element_();
  return { video: video as unknown as HTMLVideoElement, seeks: video.seeks, decoded };
}

async function importClip(webCodecs: string, element: string, changes: Partial<RequestMediaFramesArgs> = {}, dataUrl?: string) {
  const browser = installBrowser(webCodecs, element, dataUrl);
  const calls: { action: string; args: Record<string, unknown> }[] = [];
  const notices: MediaImportNoticeV1[] = [];
  const outcome = await runMediaFramesV1({ ...effect, ...changes }, { blob: clip(), name: "walk.mov" }, async (action, args) => { calls.push({ action, args: args ?? {} }); }, app, new AbortController().signal, undefined, () => browser.video, (notice) => notices.push(notice));
  return { ...browser, calls, notices, outcome, frames: calls.filter((call) => call.action === "frame") };
}

afterEach(() => vi.unstubAllGlobals());

describe("video import tiers", () => {
  it.each(cases.tiers)("$id", async (row) => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const run = await importClip(row.webCodecs, row.element);
    if (row.expected === "codec-unsupported") {
      expect(run.outcome).toBe("failed");
      expect(run.calls).toEqual([]);
      expect(run.notices).toEqual([{ code: "codec-unsupported", file: "walk.mov", codec: hevc.codecString }]);
      return;
    }
    expect(run.outcome).toBe("done");
    expect(run.decoded.length > 0).toBe(row.expected === "webcodecs");
    expect(run.seeks.length > 0).toBe(row.expected === "element");
    expect(run.frames.map((call) => call.args.index)).toEqual([...times.keys()]);
    run.frames.forEach((call, index) => expect(call.args.timestampMs as number).toBeCloseTo(times[index]!, 3));
    expect(run.calls.at(-1)).toMatchObject({ action: "done", args: { codec: "hevc", frameCount: times.length, sampledCount: times.length } });
  });

  it("spreads the frame limit from the first to the last real frame and says so", async () => {
    const run = await importClip("supported", "plays", { sampleStride: 1, maxFrames: 4 });
    expect(run.frames.map((call) => call.args.timestampMs)).toEqual([0, 6, 12, 18].map((index) => expect.closeTo(times[index]!, 3)));
    expect(run.notices).toEqual([{ code: "frames-spread", file: "walk.mov", kept: 4, eligible: times.length, seconds: 1 }]);
  });

  it("seeks the element into the middle of each real frame", async () => {
    const run = await importClip("absent", "plays", { sampleStride: 1, maxFrames: 0 });
    run.seeks.slice(0, -1).forEach((seek, index) => expect(seek * 1000).toBeCloseTo((times[index]! + times[index + 1]!) / 2, 3));
  });

  it("sends a picture above one request in chunks the program reassembles", async () => {
    const dataUrl = `data:image/jpeg;base64,${"A".repeat(IMPORT_CHUNK_BYTES * 2)}`;
    const run = await importClip("supported", "plays", { maxFrames: 1 }, dataUrl);
    expect(run.frames.map((call) => [call.args.chunk, call.args.chunkCount, call.args.index])).toEqual([[0, 3, 0], [1, 3, 0], [2, 3, 0]]);
    expect(run.frames.map((call) => call.args.payload).join("")).toBe(dataUrl);
    expect(run.frames.every((call) => (call.args.payload as string).length <= IMPORT_CHUNK_BYTES)).toBe(true);
  });

  it("imports every picked video as its own run", async () => {
    installBrowser("supported", "plays");
    const calls: string[] = [];
    const file = (name: string) => new File([Buffer.from(hevc.base64, "base64")], name, { type: "video/quicktime" }) as unknown as globalThis.File;
    expect(await importPickedVideosV1([file("a.mov"), file("b.mov")], effect, async (action) => { calls.push(action); }, app, new AbortController().signal, () => {})).toBe("done");
    expect(calls.filter((action) => action === "done")).toHaveLength(2);
  });

  it("reads the video import a file request declares and keeps it out of the other arguments", () => {
    const declared = { frameAction: "frame", doneAction: "done", fallbackAction: "fallback", sampleStride: 5, maxFrames: 200n, maxLongEdgePx: 1600, fpsHint: 0 };
    expect(declaredVideoImportV1({ streamId: "s", videoImport: declared })).toEqual({ retained: { streamId: "s" }, video: { ...declared, maxFrames: 200 } });
    expect(declaredVideoImportV1({ streamId: "s" })).toBeNull();
    expect(declaredVideoImportV1(undefined)).toBeNull();
  });

  it.each(cases.notices)("words the $notice.code notice in both languages", (row) => {
    expect(mediaImportNoticeTextV1(row.notice as MediaImportNoticeV1, "en")).toBe(row.en);
    expect(mediaImportNoticeTextV1(row.notice as MediaImportNoticeV1, "de-CH")).toBe(row.de);
  });
});

describe("staged import selection", () => {
  it("carries a camera file of the required size", () => {
    expect(MEDIA_IMPORT_STAGED_MAXIMUM_FILE_BYTES).toBeGreaterThanOrEqual(selection.admittedFileBytes);
    const contents = `data:image/jpeg;base64,${Buffer.alloc(selection.admittedFileBytes).toString("base64")}`;
    expect(stagedImportSelectionV1([{ name: "camera.jpg", contents }]).refused).toEqual([]);
  });

  it("imports the rest of a selection with an oversized photo", () => {
    const sized = (bytes: number | string) => (bytes === "maximum" ? MEDIA_IMPORT_STAGED_MAXIMUM_FILE_BYTES : bytes === "maximum+200" ? MEDIA_IMPORT_STAGED_MAXIMUM_FILE_BYTES + 200 : (bytes as number));
    const opened = selection.files.map((file) => ({ name: file.name, contents: `data:image/jpeg;base64,${Buffer.alloc(sized(file.bytes)).toString("base64")}` }));
    const { admitted, refused } = stagedImportSelectionV1(opened);
    expect(admitted.map((file) => file.name)).toEqual(selection.admitted);
    expect(refused).toEqual(selection.refused);
    expect(admitted.every((file) => file.contents.length <= MEDIA_IMPORT_STAGED_MAXIMUM_BYTES)).toBe(true);
  });
});

describe("scoped pick controls", () => {
  it("does not abort after confirmed finish and aborts a failed file once", async () => {
    const scoped = { actions: [{ id: "importPickBegin" }, { id: "importAbort" }] } as unknown as Parameters<typeof importOpenedFilesV1>[0];
    const calls: string[] = [];
    const control = trackImportPickControlsV1(async (action) => { calls.push(action); });
    await importOpenedFilesV1(scoped, [{ name: "a", contents: "x" }], "importFramePayload", true, async () => {}, new AbortController().signal, undefined, { pickSequence: "7" }, control.dispatch);
    await control.abortIfActive("7");
    expect(calls).toEqual(["importPickFinish"]);
    calls.length = 0;
    const failed = trackImportPickControlsV1(async (action) => { calls.push(action); });
    await expect(importOpenedFilesV1(scoped, [{ name: "a", contents: "x" }], "importFramePayload", true, async () => { throw new Error("refused"); }, new AbortController().signal, undefined, { pickSequence: "8" }, failed.dispatch)).rejects.toThrow("refused");
    await failed.abortIfActive("8");
    expect(calls).toEqual(["importAbort"]);
  });
});

it("passes the picture picker's document and revision through to the import command", async () => {
  const calls: { action: string; args: Record<string, unknown> }[] = [];
  const captured = {
    mode: "image", id: "image-0", imageDocument: "picture-document",
    imageRevision: Buffer.alloc(32, 7).toString("base64"),
  };
  const result = await importOpenedFilesV1(
    { actions: [] }, [{ name: "picture.png", contents: "data:image/png;base64,AAAA" }], "gltfImportFiles", false,
    async (action, args) => { calls.push({ action, args: args ?? {} }); }, new AbortController().signal, undefined, captured,
  );
  expect(result).toBe("done");
  expect(calls).toMatchObject([{ action: "gltfImportFiles", args: { ...captured, name: "picture.png", payload: "data:image/png;base64,AAAA" } }]);
});

it.each(["cancel before dispatch", "cancel before receipt", "later refusal"] as const)("retires unscoped staging on %s", async (scenario) => {
  const app = { actions: [{ id: "importAbort" }] } as Parameters<typeof importOpenedFilesV1>[0];
  const abort = new AbortController();
  const calls: string[] = [];
  const original = new Error("file refused");
  if (scenario === "cancel before dispatch") abort.abort();
  const result = importOpenedFilesV1(
    app, [{ name: "scene.gltf", contents: "x" }, { name: "scene.bin", contents: "y" }], "gltfImportFiles", true,
    async (action, args) => {
      calls.push(`${action}:${args?.name}`);
      if (scenario === "cancel before receipt") {
        abort.abort();
        throw abort.signal.reason;
      }
      if (args?.name === "scene.bin") throw original;
    },
    abort.signal, undefined, undefined, async (action, args) => {
      calls.push(action);
      expect(args).toEqual({});
    },
  );
  if (scenario === "later refusal") await expect(result).rejects.toBe(original);
  else expect(await result).toBe("cancelled");
  expect(calls).toEqual(scenario === "cancel before dispatch" ? []
    : scenario === "cancel before receipt" ? ["gltfImportFiles:scene.gltf", "importAbort"]
    : ["gltfImportFiles:scene.gltf", "gltfImportFiles:scene.bin", "importAbort"]);
});

it("carries a distinct reservation through each complete multipart file and no reservation for a single page", async () => {
  const calls: { action: string; args?: Readonly<Record<string, unknown>> }[] = [];
  const send = async (action: string, args?: Readonly<Record<string, unknown>>) => { calls.push({ action, args }); };
  const page = "A".repeat(IMPORT_CHUNK_BYTES);
  const files = [{ name: "same.glb", contents: page + "Q" }, { name: "same.glb", contents: page + "R" }, { name: "one.bin", contents: "s" }];
  const outcome = await importOpenedFilesV1({ actions: [] }, files, "gltfImportFiles", true, send, new AbortController().signal, undefined, undefined, send, send);
  expect(outcome).toBe("done");
  const starts = calls.filter(({action}) => action === "beginFileImportStaging");
  const body = calls.filter(({action}) => action === "gltfImportFiles").map(({args}) => args);
  expect(starts).toHaveLength(2);
  expect(starts[0]?.args?.importRun).not.toBe(starts[1]?.args?.importRun);
  expect(starts.map(({args}) => args?.importAction)).toEqual(["gltfImportFiles", "gltfImportFiles"]);
  expect(body.map(args => args?.importRun)).toEqual([
    starts[0]?.args?.importRun, starts[0]?.args?.importRun, starts[1]?.args?.importRun, starts[1]?.args?.importRun, undefined,
  ]);
  expect(body.map(args => args?.index)).toEqual([0, 0, 1, 1, 2]);
  expect(calls.some(({action}) => action === "cancelFileImportStaging")).toBe(false);
});

it("cancels a large text import during chunk planning before dispatching any bytes", async () => {
  const controller = new AbortController();
  const reason = new DOMException("Selection cancelled", "AbortError");
  const send = vi.fn(async () => {});
  queueMicrotask(() => controller.abort(reason));
  const result = await importOpenedFilesV1(
    { actions: [] }, [{ name: "scene.gltf", contents: "x😀".repeat(200_000) }], "gltfImportFiles", true, send, controller.signal,
  );
  expect(result).toBe("cancelled");
  expect(send).not.toHaveBeenCalled();
});
