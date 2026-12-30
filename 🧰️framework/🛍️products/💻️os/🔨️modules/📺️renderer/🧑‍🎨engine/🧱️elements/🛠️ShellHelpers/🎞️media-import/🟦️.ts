/** 🎞️ Chunked file import and the `requestMediaFrames` MJPEG / WebCodecs / `<video>` tiered decode pipeline.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | ShellHelpers}, which re-exports every public name below so import specifiers stay unchanged.
 */

import { type AppDefinition, NATURAL_FILE_PORT_ID } from "@semio-tech/framework";
import { ACTOR_BYTE_PAGE_BYTES } from "@semio-tech/framework/actor/page";
import { SHARD_COMMAND_MAXIMUM_PAGES } from "@semio-tech/framework/actor/shard-client/wire";
import { encodeAppCommand } from "@semio-tech/framework/app-channel";
import { encodePackValue } from "@semio-tech/framework/packs";
import { hopTrace } from "@semio-tech/framework-trace";
import { type ContinuationCancel, type ContinuationScheduler, hostContinuations } from "@semio-tech/framework/async/continuation";
import { BEGIN_FILE_IMPORT_STAGING_ACTION_ID, CANCEL_FILE_IMPORT_STAGING_ACTION_ID, IMPORT_ARGUMENT_RUN, IMPORT_CHUNK_BYTES, importChunkArguments, importPayloadChunks, planImportPayloadChunks, type ImportPayloadPlan } from "@semio-tech/framework";
import { requestFileSelectionV1 } from "../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { probeAviMjpeg, runAviMjpegFrames } from "./🎞️avi-mjpeg/🟦️.ts";
import { probeMp4VideoV1, type Mp4VideoTrackV1 } from "./🎞️bmff/🟦️.ts";
import { planFramesV1 } from "./🎞️frame-plan/🟦️.ts";
import { decodeMp4FramesV1, encodeStillV1, webCodecsSupportsV1 } from "./🎞️webcodecs/🟦️.ts";
import { type MediaImportNoticeV1 } from "./📣️notices/🟦️.ts";

export { mediaImportNoticeSeverityV1, mediaImportNoticeTextV1, type MediaImportNoticeV1 } from "./📣️notices/🟦️.ts";
import { type EffectDispatchOne } from "../🔩️plumbing/🚀️effect-dispatch/🟦️.ts";

//#region ShellHelpers
/** 🚧️ The most UTF-8 bytes of one imported or pasted content that fit the default command wire of a program
 * (`RUNTIME_COMMAND_WIRE_MAXIMUM`, 65 536 bytes) beside its other arguments: a file of about 48 KB as a data URL. */
export const COMMAND_WIRE_CONTENT_BYTES = 64_000;

/** 🎚️ The programs whose command bridge declares a larger wire for their own imports. */
const OWN_COMMAND_WIRE_PROGRAMS: ReadonlySet<string> = new Set(["raster", "flow", "block", "animate"]);

/** 🎯️ The single import actions with a larger wire of their own, in programs whose other apps keep the default one. */
const OWN_COMMAND_WIRE_ACTIONS: ReadonlySet<string> = new Set(["stdio-mesh/gltfImportFiles", "gis/importElevationGridFile", "gis/importMapFileContent", "gis/importTerrainFile", "lowpoly/importMeshFile", "lowpoly/importPaintTexture", "shooting/importAsset", "shooting/replaceAsset"]);

/** 📝️ The most markup bytes dropped or pasted files may become as text of one command, leaving room for the escaping of its arguments;
 * a larger file takes its own file route. Unbounded for a program with its own command wire. */
export function commandWireMarkupBytesV1(pluginId: string): number {
  return OWN_COMMAND_WIRE_PROGRAMS.has(pluginId) ? Number.POSITIVE_INFINITY : COMMAND_WIRE_CONTENT_BYTES - 8_000;
}

/** ⛔️ Whether sending this content to the program as one command would exceed the command wire of the program or of the named import action. */
export function exceedsCommandWireV1(pluginId: string, content: string, action?: string): boolean {
  return !OWN_COMMAND_WIRE_PROGRAMS.has(pluginId) && !OWN_COMMAND_WIRE_ACTIONS.has(`${pluginId}/${action}`) && (content.length > COMMAND_WIRE_CONTENT_BYTES || new TextEncoder().encode(content).length > COMMAND_WIRE_CONTENT_BYTES);
}

/** 📤️ D3 fan-out: one {@link EffectDispatchOne} call per opened file, and — since wave B59 — one call per
 * `planImportPayloadChunks` chunk of each file, so no single import command asks the guest for a
 * contiguous block above its own per-request ceiling. A file that fits one chunk dispatches exactly one
 * call whose args are the pre-B59 `{payload, name}` plus the chunk envelope naming itself as `0` of `1`.
 *
 * 🧯 The chunks of one file are dispatched in ORDER and awaited one at a time: the guest's staging
 * (`ImportStaging`, `🎠️kernel/🦀️.rs`) refuses a gap rather than resuming into bytes nobody can account for, so a
 * concurrent fan-out would cost the whole file. `progress(completed, total)` counts chunks over every picked file; an
 * aborted `signal` stops planning or dispatch and retires the unfinished reservation. */
export async function dispatchOpenedFiles(
  opened: readonly { readonly contents: string; readonly name: string; readonly args?: Readonly<Record<string, unknown>> }[],
  importAction: string,
  multiple: boolean,
  dispatchOne: EffectDispatchOne,
  signal?: AbortSignal,
  progress?: (completed: number, total: number) => void,
  retainedArgs?: Readonly<Record<string, unknown>>,
  dispatchStaging?: EffectDispatchOne,
): Promise<void> {
  const total = opened.length;
  const plans: ImportPayloadPlan[] = [];
  let chunks = 0;
  for (const file of opened) {
    const steps = planImportPayloadChunks(file.contents);
    for (;;) {
      signal?.throwIfAborted();
      const next = steps.next();
      if (next.done) {
        plans.push(next.value);
        chunks += next.value.chunkCount;
        break;
      }
      await hostContinuations.yieldContinuation();
    }
  }
  let completed = 0;
  for (let index = 0; index < opened.length; index += 1) {
    const file = opened[index]!;
    const plan = plans[index]!;
    const staged = dispatchStaging !== undefined && plan.chunkCount > 1
      ? { [IMPORT_ARGUMENT_RUN]: crypto.getRandomValues(new Uint32Array(4)).join("-"), importAction } : undefined;
    signal?.throwIfAborted();
    try {
      if (staged !== undefined) await dispatchStaging?.(BEGIN_FILE_IMPORT_STAGING_ACTION_ID, staged);
      for (let chunk = 0; chunk < plan.chunkCount; chunk++) {
        signal?.throwIfAborted();
        const page = plan.chunkAt(chunk);
        await dispatchOne(importAction, {
          ...retainedArgs, ...file.args,
          ...importChunkArguments(file.name, page, multiple ? { index, total } : undefined),
          ...(typeof retainedArgs?.pickSequence === "string" ? { pickSequence: retainedArgs.pickSequence } : {}),
          ...(staged === undefined ? {} : { [IMPORT_ARGUMENT_RUN]: staged[IMPORT_ARGUMENT_RUN] }),
        });
        completed += 1;
        progress?.(completed, chunks);
      }
    } catch (error) {
      if (staged !== undefined) {
        try { await dispatchStaging?.(CANCEL_FILE_IMPORT_STAGING_ACTION_ID, staged); }
        catch (failure) { console.warn("[os-shell] file staging cleanup was not confirmed", failure); }
      }
      throw error;
    }
  }
}

const pickGlobal = globalThis as typeof globalThis & { __semioImportPickStateV1?: { next: bigint; owners: Map<string, { readonly sequence: string; readonly cancel: AbortController }> } };
const pickState = pickGlobal.__semioImportPickStateV1 ??= { next: 0n, owners: new Map() };

/** 📄️ Whether an import invocation can start the whole-file operation. */
export function importChunkCompletesFileV1(args: Readonly<Record<string, unknown>> | undefined): boolean {
  const chunk = args?.chunk, count = args?.chunkCount;
  if (typeof chunk !== "number" || typeof count !== "number" || !Number.isSafeInteger(chunk) || !Number.isSafeInteger(count) || chunk < 0 || count < 1 || chunk >= count) return true;
  return chunk + 1 === count;
}

/** 🪪️ Reserves an ordered pick for one mounted owner before any asynchronous file work. */
export function reserveImportPickV1(owner: string): { readonly sequence: string; readonly signal: AbortSignal; readonly current: () => boolean; readonly release: () => void } {
  if (pickState.next >= 9999999999999999999n) throw new Error("import-pick.sequence-exhausted");
  const sequence = (++pickState.next).toString();
  pickState.owners.get(owner)?.cancel.abort();
  const entry = { sequence, cancel: new AbortController() };
  pickState.owners.set(owner, entry);
  return { sequence, signal: entry.cancel.signal, current: () => pickState.owners.get(owner) === entry, release: () => { if (pickState.owners.get(owner) === entry) pickState.owners.delete(owner); } };
}

/** 🚦️ Waits for owner admission before any file payload is read or dispatched. */
export async function beginReservedImportPickV1(pick: ReturnType<typeof reserveImportPickV1>, dispatch: EffectDispatchOne): Promise<void> {
  await dispatch("importPickBegin", { pickSequence: pick.sequence });
  if (!pick.current()) throw new Error("import-pick.superseded");
}

/** 🏁️ Requires the exact operation terminal before admitting the next pick step. */
export function awaitImportPickTerminalV1(watch: ((receive: (completion: { readonly fault?: unknown }) => void) => () => void) | undefined, current: () => boolean, requestCancel?: () => void, signal?: AbortSignal, onUnconfirmed?: () => void): Promise<void> {
  return new Promise((resolve, reject) => {
    const unconfirmed = "import-pick.completion-unconfirmed";
    if (watch === undefined) {
      onUnconfirmed?.();
      reject(new Error(unconfirmed));
      return;
    }
    let done = false;
    let requested = false;
    let unwatch = () => {};
    const cancel = () => { if (!requested) { requested = true; requestCancel?.(); } };
    const finish = (error?: string) => {
      if (done) return;
      done = true;
      clearTimeout(deadline);
      clearInterval(ownerCheck);
      signal?.removeEventListener("abort", cancel);
      unwatch();
      if (error === undefined) resolve(); else reject(new Error(error));
    };
    const deadline = setTimeout(() => onUnconfirmed?.(), 30000);
    const ownerCheck = setInterval(() => { if (!current()) finish("import-pick.owner-retired"); }, 250);
    signal?.addEventListener("abort", cancel, { once: true });
    if (signal?.aborted) cancel();
    try { unwatch = watch((completion) => finish(completion.fault === undefined ? undefined : "import-pick.control-refused")); } catch {
      if (done) return;
      finish(unconfirmed);
      cancel();
      onUnconfirmed?.();
    }
    if (done) unwatch();
  });
}

/** ⛔️ The verb an app declares to free an import a host stopped part-way (remodel's `importAbort {reason?}`): a host sends it
 * without a reason — a person's cancel — once a cancelled import has handed the guest at least one chunk, so the open import
 * transaction leaves zero trace instead of refusing every later verb with `toolTransaction.open`. */
export const IMPORT_ABORT_ACTION_ID = "importAbort";

/** 🧾️ Retires cleanup only after a finish or abort receives its terminal success. */
export function trackImportPickControlsV1(send: EffectDispatchOne): Readonly<{ dispatch: EffectDispatchOne; abortIfActive: (sequence: string) => Promise<void> }> {
  let retired = false;
  const dispatch: EffectDispatchOne = async (action, args) => {
    await send(action, args);
    if (action === "importPickFinish" || action === IMPORT_ABORT_ACTION_ID) retired = true;
  };
  return { dispatch, abortIfActive: async (sequence) => { if (!retired) await dispatch(IMPORT_ABORT_ACTION_ID, { pickSequence: sequence }); } };
}

/** 📥️ {@link dispatchOpenedFiles} as one cancellable task. On failure it retires a submitted import when the app
 * declares {@link IMPORT_ABORT_ACTION_ID}. A user cancellation returns `"cancelled"` and other transfer errors rethrow. */
export async function importOpenedFilesV1(
  app: Pick<AppDefinition, "actions">,
  opened: readonly { readonly contents: string; readonly name: string; readonly args?: Readonly<Record<string, unknown>> }[],
  importAction: string,
  multiple: boolean,
  dispatchOne: EffectDispatchOne,
  signal: AbortSignal,
  progress?: (completed: number, total: number) => void,
  retainedArgs?: Readonly<Record<string, unknown>>,
  dispatchControl: EffectDispatchOne = dispatchOne,
  dispatchStaging?: EffectDispatchOne,
): Promise<"done" | "cancelled"> {
  let submitted = false;
  try {
    await dispatchOpenedFiles(opened, importAction, multiple, (action, args) => {
      submitted = true;
      return dispatchOne(action, args);
    }, signal, progress, retainedArgs, dispatchStaging);
    if (typeof retainedArgs?.pickSequence === "string" && app.actions.some((action) => action.id === "importPickBegin")) {
      signal.throwIfAborted();
      await dispatchControl("importPickFinish", { pickSequence: retainedArgs.pickSequence });
    }
    return "done";
  } catch (error) {
    const sequence = retainedArgs?.pickSequence;
    if (typeof sequence === "string" && app.actions.some((action) => action.id === "importPickBegin")) await dispatchControl(IMPORT_ABORT_ACTION_ID, { pickSequence: sequence });
    else if (submitted && app.actions.some((action) => action.id === IMPORT_ABORT_ACTION_ID)) {
      try { await dispatchControl(IMPORT_ABORT_ACTION_ID, {}); }
      catch (failure) { console.warn("[os-shell] import cleanup was not confirmed", failure); }
    }
    if (!signal.aborted) throw error;
    return "cancelled";
  }
}

/** 🔁️ D2: schedules `action` onto `dispatchOne` after `delayMs` through the host's ONE
 * {@link ContinuationScheduler} — `delayMs <= 0` is an unthrottled macrotask, never a timer; a
 * positive `delayMs` is a real deadline. Tests pass {@link createContinuationScheduler} over
 * {@link createVirtualContinuationHost}'s ports instead of driving fake timers. Returns the cancel.
 *
 * 🛑️ Why this is not `setTimeout`: every `rearm()` in the flow/generation2d/generation3d command set
 * asks for `delay_ms: 0`, and the host answers each one by re-entering `applyHostEffects` from inside
 * the PREVIOUS dispatch's callback — a textbook nested zero-delay chain. Chrome clamps exactly that
 * shape to ~1 tick/s in a hidden, unfocused or headless renderer, which is where this ticket's
 * measured ~24 s per extension hop came from (two silent ~11-13 s gaps per hop against a 0.58 s
 * native baseline, `📓️audit-extension-hop-latency-2026-09-12.md`). Evaluation must keep converging
 * when nobody is looking at the tab; only paint may stop.
 *
 * 🩺 The scheduled dispatch has no awaiting caller, so its rejection is reported HERE and named — an
 * unnamed unhandled `SemioFaultError` is exactly how the deferred `flowEvalTick` re-arm's
 * `missing field \`locale\`` reached the page with nothing pointing at the dispatch that raised it
 * (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). */
export function scheduleDispatchAction(
  action: string,
  args: Record<string, unknown> | undefined,
  delayMs: number,
  dispatchOne: EffectDispatchOne,
  scheduler: ContinuationScheduler = hostContinuations,
): ContinuationCancel {
  const closeArm = hopTrace.open("arm", { action, delayMs });
  return scheduler.schedule(() => {
    closeArm();
    void dispatchOne(action, args).catch((error: unknown) => console.error(`scheduled dispatch of "${action}" failed`, error));
  }, delayMs);
}

//#region RequestMediaFrames
/** ⏱️ Target times for a video without a sample table: the {@link planFramesV1 | plan} over its duration at `fpsHint`
 * (`0` = 30) frames per second. */
export function sampleMediaFrameTimestampsMs(durationMs: number, sampleStride: number, maxFrames: number, fpsHint: number): number[] {
  const fps = fpsHint > 0 ? fpsHint : 30;
  if (!(durationMs > 0)) return [];
  return planFramesV1(Math.ceil((durationMs * fps) / 1000 - 1e-6), sampleStride, maxFrames).indexes.map((index) => (index * 1000) / fps);
}

/** ⏹️ What a media-frames decode reports and obeys while it runs: each dispatched frame (`completed` of `total`), the
 * signal that stops it before the next frame and the notices a person should see. */
export type MediaFramesRunV1 = { readonly signal: AbortSignal; readonly frame: (completed: number, total: number) => void; readonly notify?: (notice: MediaImportNoticeV1) => void };

/** ⏹️ A run nothing cancels — a decode driven directly (tests, a tier on its own). */
const MEDIA_FRAMES_UNCANCELLABLE_RUN_V1: MediaFramesRunV1 = { signal: new AbortController().signal, frame: () => {} };

/** 🎞️ D5 `RequestMediaFrames` fields the decode tiers need, decoupled from the raw `Effect`
 * union member shape so orchestration functions take a plain, easily-constructed-in-tests object. */
export type RequestMediaFramesArgs = {
  readonly frameAction: string;
  readonly doneAction: string;
  readonly fallbackAction: string;
  readonly sampleStride: number;
  readonly maxFrames: number;
  readonly maxLongEdgePx: number;
  readonly fpsHint: number;
  readonly args?: Record<string, unknown>;
};

/** 🧳️ The most data-URL characters one import may stage — TS twin of Rust `kernel::IMPORT_STAGING_MAXIMUM_BYTES`. */
export const MEDIA_IMPORT_STAGED_MAXIMUM_BYTES = 1792 * IMPORT_CHUNK_BYTES;

/** 📸️ The largest file whose data URL one staged import holds: base64 spends four characters on three bytes, and the
 * `data:…;base64,` head takes at most 128. */
export const MEDIA_IMPORT_STAGED_MAXIMUM_FILE_BYTES = Math.floor((MEDIA_IMPORT_STAGED_MAXIMUM_BYTES - 128) / 4) * 3;

/** 🚧️ Splits a selection into the files one staged import can carry and the names of those it cannot, so that one
 * oversized photo never costs the rest of the selection. */
export function stagedImportSelectionV1<File extends { readonly contents: string; readonly name: string }>(opened: readonly File[]): { readonly admitted: readonly File[]; readonly refused: readonly string[] } {
  return {
    admitted: opened.filter((file) => file.contents.length <= MEDIA_IMPORT_STAGED_MAXIMUM_BYTES),
    refused: opened.filter((file) => file.contents.length > MEDIA_IMPORT_STAGED_MAXIMUM_BYTES).map((file) => file.name),
  };
}

/** 🍕️ Sends an action whose string `payload` outgrows one request in {@link importPayloadChunks} pieces; the program's
 * framework staging reassembles them before the action runs. */
function chunkedDispatchV1(dispatchOne: EffectDispatchOne, signal: AbortSignal): EffectDispatchOne {
  return async (action, args) => {
    const payload = args?.payload;
    if (typeof payload !== "string") return dispatchOne(action, args);
    for (const page of importPayloadChunks(payload)) {
      signal.throwIfAborted();
      await dispatchOne(action, { ...args, ...importChunkArguments(String(args!.name), page) });
    }
  };
}

const codecLabel = (track: Mp4VideoTrackV1 | null): string => (track === null ? "unknown" : track.family === "other" ? track.fourcc : track.family);

/** 🎯️ Plans a probed track and says so when the frame limit changed the sampling. */
function planTrack(track: Mp4VideoTrackV1, effect: RequestMediaFramesArgs, name: string, run: MediaFramesRunV1): number[] {
  const plan = planFramesV1(track.shownInTimeOrder.length, effect.sampleStride, effect.maxFrames);
  if (plan.spread) run.notify?.({ code: "frames-spread", file: name, kept: plan.indexes.length, eligible: plan.eligible, seconds: Math.round(track.durationMs / 1000) });
  return plan.indexes.map((index) => track.shownInTimeOrder[index]!);
}

/** ⚡️ Tier 1: one {@link decodeMp4FramesV1} pass over the planned samples, then `doneAction`. */
async function runWebCodecsFrames(track: Mp4VideoTrackV1, blob: Blob, effect: RequestMediaFramesArgs, name: string, dispatchOne: EffectDispatchOne, run: MediaFramesRunV1): Promise<void> {
  const targets = planTrack(track, effect, name, run);
  let sampledCount = 0;
  await decodeMp4FramesV1(track, blob, targets, effect.maxLongEdgePx, run.signal, async (still, sample) => {
    await dispatchOne(effect.frameAction, { payload: still.dataUrl, name, frameIndex: sampledCount, timestampMs: track.samples[sample]!.timeMs, index: sampledCount, total: targets.length, width: still.width, height: still.height, ...effect.args });
    sampledCount += 1;
    run.frame(sampledCount, targets.length);
  });
  if (sampledCount === 0) throw new Error("media-frames.no-picture-decoded");
  run.signal.throwIfAborted();
  await dispatchOne(effect.doneAction, { name, durationMs: track.durationMs, frameCount: track.shownInTimeOrder.length, sampledCount, width: track.width, height: track.height, codec: codecLabel(track), ...effect.args });
}

function waitForVideoEvent(video: HTMLVideoElement, type: string, signal?: AbortSignal): Promise<void> {
  return new Promise((resolve, reject) => {
    if (signal?.aborted) return reject(signal.reason);
    const settle = (outcome: () => void) => {
      video.removeEventListener(type, done);
      video.removeEventListener("error", broken);
      signal?.removeEventListener("abort", abort);
      outcome();
    };
    const done = () => settle(resolve);
    const broken = () => settle(() => reject(new Error("media-frames.video-element-refused")));
    const abort = () => settle(() => reject(signal!.reason));
    video.addEventListener(type, done);
    video.addEventListener("error", broken);
    signal?.addEventListener("abort", abort, { once: true });
  });
}

/** 🎞️ Tier 2: seeks `video` to each planned time, captures the landed picture and dispatches it, then `doneAction`. With a
 * probed `track` the times are the file's real frame times (aimed at the middle of each frame); without one they come from
 * {@link sampleMediaFrameTimestampsMs}. A video without pictures (audio only, or a codec the element cannot decode) throws. */
export async function runTier2VideoFrames(video: HTMLVideoElement, effect: RequestMediaFramesArgs, name: string, dispatchOne: EffectDispatchOne, run: MediaFramesRunV1 = MEDIA_FRAMES_UNCANCELLABLE_RUN_V1, track: Mp4VideoTrackV1 | null = null): Promise<void> {
  if (video.readyState < 1) await waitForVideoEvent(video, "loadedmetadata", run.signal);
  if (!Number.isFinite(video.duration)) {
    video.currentTime = Number.MAX_SAFE_INTEGER;
    await waitForVideoEvent(video, "seeked", run.signal);
  }
  const width = video.videoWidth || 0;
  const height = video.videoHeight || 0;
  if (width === 0 || height === 0) throw new Error("media-frames.no-picture-decoded");
  const timed = track !== null && track.shownInTimeOrder.length > 0;
  const durationMs = timed ? track.durationMs : Number.isFinite(video.duration) ? video.duration * 1000 : 0;
  const targets = timed
    ? planTrack(track, effect, name, run).map((sample) => {
        const timeMs = track.samples[sample]!.timeMs;
        const next = track.shownInTimeOrder[track.shownInTimeOrder.indexOf(sample) + 1];
        return { timeMs, seekMs: (timeMs + (next === undefined ? durationMs : track.samples[next]!.timeMs)) / 2 };
      })
    : sampleMediaFrameTimestampsMs(durationMs, effect.sampleStride, effect.maxFrames, effect.fpsHint).map((timeMs) => ({ timeMs, seekMs: timeMs }));
  if (!timed) {
    const fps = effect.fpsHint > 0 ? effect.fpsHint : 30;
    const eligible = Math.ceil((durationMs * fps) / 1000 / Math.max(1, effect.sampleStride));
    if (effect.maxFrames > 0 && eligible > effect.maxFrames) run.notify?.({ code: "frames-spread", file: name, kept: targets.length, eligible, seconds: Math.round(durationMs / 1000) });
  }
  const total = targets.length;
  if (total === 0) throw new Error("media-frames.no-duration");
  for (let index = 0; index < total; index += 1) {
    run.signal.throwIfAborted();
    const { timeMs, seekMs } = targets[index]!;
    video.currentTime = seekMs / 1000;
    await waitForVideoEvent(video, "seeked", run.signal);
    const still = encodeStillV1(video, width, height, 0, effect.maxLongEdgePx);
    await dispatchOne(effect.frameAction, { payload: still.dataUrl, name, frameIndex: index, timestampMs: timeMs, index, total, width: still.width, height: still.height, ...effect.args });
    run.frame(index + 1, total);
  }
  run.signal.throwIfAborted();
  await dispatchOne(effect.doneAction, { name, durationMs, frameCount: timed ? track.shownInTimeOrder.length : total, sampledCount: total, width, height, codec: codecLabel(track), ...effect.args });
}

function bytesFromDataUrl(dataUrl: string): Uint8Array {
  const binary = atob(dataUrl.slice(dataUrl.indexOf(",") + 1));
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

function bytesToDataUrl(bytes: Uint8Array, mime: string): string {
  let binary = "";
  for (let i = 0; i < bytes.length; i += 0x8000) binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return `data:${mime};base64,${btoa(binary)}`;
}

/** 🎞️ D5 source: the video a `RequestMediaFrames` decodes — its `payload` data URL already in hand (a drop zone; named
 * `video`), else the one file the native picker returns; `null` when the person picks nothing. */
export type MediaFramesSource = { readonly name: string } & ({ readonly bytes: Uint8Array } | { readonly blob: Blob });
export async function requestMediaFramesSourceV1(accept: string, payload: string | undefined): Promise<MediaFramesSource | null> {
  if (payload) return { bytes: bytesFromDataUrl(payload), name: "video" };
  const opened = await requestFileSelectionV1(accept || "video/*", false);
  return opened.length === 0 ? null : { blob: opened[0]!, name: opened[0]!.name };
}

/** 🎞️ D5 as one cancellable task. The one video path of every import: AVI/MJPEG directly; else the container's video track
 * through `VideoDecoder` when the browser supports its codec; else the `<video>` element; else the program's own decoder
 * (`fallbackAction` with the file, only for codecs it can read and files it can stage); else a `notify` naming why.
 * `signal` stops it before the next frame: `"cancelled"`, no done or fallback dispatch, and — when a frame already reached
 * the guest and the app declares {@link IMPORT_ABORT_ACTION_ID} — that abort, so the streamed import leaves zero trace. */
export async function runMediaFramesV1(
  effect: RequestMediaFramesArgs,
  source: MediaFramesSource,
  dispatchOne: EffectDispatchOne,
  app: Pick<AppDefinition, "actions">,
  signal: AbortSignal,
  progress?: (completed: number, total: number) => void,
  createVideoElement: () => HTMLVideoElement = () => document.createElement("video"),
  notify?: (notice: MediaImportNoticeV1) => void,
): Promise<"done" | "cancelled" | "failed"> {
  const { name } = source;
  const blob = "blob" in source ? source.blob : new Blob([new Uint8Array(source.bytes)], { type: "video/mp4" });
  let submitted = false;
  const chunked = chunkedDispatchV1(dispatchOne, signal);
  const dispatch: EffectDispatchOne = (action, args) => {
    submitted = true;
    return chunked(action, args);
  };
  const run: MediaFramesRunV1 = { signal, frame: (completed, total) => progress?.(completed, total), notify };
  const abortPartial = async () => {
    if (submitted && app.actions.some((action) => action.id === IMPORT_ABORT_ACTION_ID)) await dispatchOne(IMPORT_ABORT_ACTION_ID, {});
  };
  const cancelled = async (): Promise<"cancelled"> => {
    await abortPartial();
    return "cancelled";
  };
  const attempt = async (tier: () => Promise<void>): Promise<boolean> => {
    try {
      signal.throwIfAborted();
      await tier();
      return true;
    } catch (error) {
      if (signal.aborted) throw error;
      if (submitted) {
        await abortPartial();
        throw error;
      }
      console.warn(`[os-shell] requestMediaFrames: a decode tier refused "${name}"`, error);
      return false;
    }
  };
  try {
    const avi = await probeAviMjpeg(blob, signal);
    if (avi && (await attempt(() => runAviMjpegFrames(avi, effect, name, dispatch, run)))) return "done";
    const track = avi ? null : await probeMp4VideoV1(blob, signal);
    if (track && track.shownInTimeOrder.length > 0 && (await webCodecsSupportsV1(track)) && (await attempt(() => runWebCodecsFrames(track, blob, effect, name, dispatch, run)))) return "done";
    const played = await attempt(async () => {
      const url = URL.createObjectURL(blob.type === "video/quicktime" ? blob.slice(0, blob.size, "video/mp4") : blob);
      const video = createVideoElement();
      video.muted = true;
      video.playsInline = true;
      video.src = url;
      try {
        await runTier2VideoFrames(video, effect, name, dispatch, run, track);
      } finally {
        video.removeAttribute("src");
        video.load();
        URL.revokeObjectURL(url);
      }
    });
    if (played) return "done";
    const readable = track === null || track.family === "avc" || track.family === "mjpeg";
    if (readable && blob.size * 4 < MEDIA_IMPORT_STAGED_MAXIMUM_BYTES * 3 - 1024) {
      await chunked(effect.fallbackAction, { payload: bytesToDataUrl(new Uint8Array(await blob.arrayBuffer()), "video/mp4"), name, ...effect.args });
      return "done";
    }
    notify?.(track === null ? { code: "unreadable", file: name } : { code: "codec-unsupported", file: name, codec: track.codec ?? track.fourcc });
    return "failed";
  } catch (error) {
    if (signal.aborted) return cancelled();
    throw error;
  }
}

/** 🎥️ The video import an app's still-file picker declares in its retained arguments, so a picked video takes the same path
 * as a video import. */
export const VIDEO_IMPORT_ARGUMENT = "videoImport";

/** 🎥️ The {@link RequestMediaFramesArgs} a `requestFileOpen` declares under {@link VIDEO_IMPORT_ARGUMENT}, with the retained
 * arguments without it; `null` when it declares none. */
export function declaredVideoImportV1(args: unknown): { readonly video: RequestMediaFramesArgs; readonly retained: Readonly<Record<string, unknown>> } | null {
  if (typeof args !== "object" || args === null || !(VIDEO_IMPORT_ARGUMENT in args)) return null;
  const { [VIDEO_IMPORT_ARGUMENT]: declared, ...retained } = args as Record<string, unknown>;
  const field = declared as Partial<Record<keyof RequestMediaFramesArgs, unknown>> | null;
  const text = (value: unknown) => (typeof value === "string" ? value : "");
  const number = (value: unknown) => (typeof value === "number" || typeof value === "bigint" ? Number(value) : 0);
  if (!field || !text(field.frameAction) || !text(field.doneAction) || !text(field.fallbackAction)) return null;
  return { retained, video: { frameAction: text(field.frameAction), doneAction: text(field.doneAction), fallbackAction: text(field.fallbackAction), sampleStride: number(field.sampleStride), maxFrames: number(field.maxFrames), maxLongEdgePx: number(field.maxLongEdgePx), fpsHint: number(field.fpsHint) } };
}

/** 🎥️ Whether a picked file is a video, by its media type or its extension. */
export function isPickedVideoV1(file: { readonly name: string; readonly type?: string }): boolean {
  return Boolean(file.type?.startsWith("video/")) || /\.(mp4|m4v|mov|webm|avi)$/i.test(file.name);
}

/** 📤️ How the shell shows what one video import tells the person. */
export type MediaImportNotifyV1 = (notice: MediaImportNoticeV1) => void;

/** 🎥️ Every picked video, one after another and each as its own import, through {@link runMediaFramesV1}; a video that
 * fails is named to the person and does not stop the next one. */
export async function importPickedVideosV1(
  videos: readonly File[],
  effect: RequestMediaFramesArgs,
  dispatchOne: EffectDispatchOne,
  app: Pick<AppDefinition, "actions">,
  signal: AbortSignal,
  notify: MediaImportNotifyV1,
  progress?: (completed: number, total: number) => void,
): Promise<"done" | "cancelled" | "failed"> {
  let outcome: "done" | "failed" = "done";
  for (const video of videos) {
    try {
      const result = await runMediaFramesV1(effect, { blob: video, name: video.name }, dispatchOne, app, signal, progress, undefined, notify);
      if (result === "cancelled") return result;
      if (result === "failed") outcome = result;
    } catch (error) {
      console.error(`[os-shell] video import of "${video.name}" stopped`, error);
      notify({ code: "interrupted", file: video.name });
      outcome = "failed";
    }
  }
  return outcome;
}

//#endregion RequestMediaFrames
//#endregion ShellHelpers

/** 📐️ Reserves the natural-file descriptor and sequence before the picker reads any payload. */
export function naturalFileMediaInputV1(formatKind: string) {
  const port = NATURAL_FILE_PORT_ID;
  const descriptor = { portId: port, kindId: formatKind, wire: { kind: "binary", format_kind: formatKind } };
  const commandBytes = SHARD_COMMAND_MAXIMUM_PAGES * ACTOR_BYTE_PAGE_BYTES;
  const emptyCommand = encodeAppCommand({
    MediaIn: { seq: Number.MAX_SAFE_INTEGER, port, descriptor: Array.from(encodePackValue(descriptor)), data: [] },
  });
  const lengthBytes = Math.ceil(Math.log2(commandBytes + 1) / 7);
  return { port, descriptor, maximumBytes: Math.max(0, commandBytes - emptyCommand.length + 1 - lengthBytes) };
}

/** 🔑️ The fault text a natural-file importer returns when a protected file's secret is missing or rejected. */
export const OPEN_SECRET_REFUSED_MARKER_V1 = "natural-file.secret-rejected";

/** 🔑️ Longest accepted secret in UTF-8 bytes. */
export const OPEN_SECRET_MAXIMUM_BYTES_V1 = 1024;

const OPEN_SECRET_MAGIC_V1 = new Uint8Array([...new TextEncoder().encode("%SEMIO-OPEN-SECRET-1"), 0]);

/** 🔑️ True when an import failed because the file's secret was missing or rejected. */
export function isOpenSecretRefusalV1(error: unknown): boolean {
  if (!(error instanceof Error)) return false;
  const fault: unknown = (error as Error & { readonly fault?: unknown }).fault;
  return error.message.includes(OPEN_SECRET_REFUSED_MARKER_V1) || (fault instanceof Uint8Array && new TextDecoder().decode(fault).includes(OPEN_SECRET_REFUSED_MARKER_V1));
}

/** 🔑️ The retry envelope: magic, secret byte length as u16 big-endian, secret UTF-8 bytes, then the unchanged file bytes. */
export function withOpenSecretV1(secret: string, bytes: Uint8Array): Uint8Array {
  const encoded = new TextEncoder().encode(secret);
  if (encoded.length > OPEN_SECRET_MAXIMUM_BYTES_V1) throw new Error("natural-file.secret-too-long");
  const out = new Uint8Array(OPEN_SECRET_MAGIC_V1.length + 2 + encoded.length + bytes.length);
  out.set(OPEN_SECRET_MAGIC_V1, 0);
  new DataView(out.buffer).setUint16(OPEN_SECRET_MAGIC_V1.length, encoded.length, false);
  out.set(encoded, OPEN_SECRET_MAGIC_V1.length + 2);
  out.set(bytes, OPEN_SECRET_MAGIC_V1.length + 2 + encoded.length);
  return out;
}
