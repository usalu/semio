import { ASSET_RESPONSE_BYTE_CAPACITY, ASSET_RESPONSE_PAGE_BYTES, ASSET_SEAL_ATTEMPTS, assetAbort, assetCancellation, assetPumping, closed, closing, failed, frameTurns, hostIoSeq, lifecycle, pendingHostIo, quarantined, runtime, scope, setAssetAbort, setAssetPumping, setHostIoSeq, suspensionLedger } from "../🧵️state/🟦️.ts";
import { macrotask, monitoredSuspension, ownedStep, post } from "../⏱️steps-and-reporting/🟦️.ts";
import { assertBrowserAssetResponseContinuation } from "../🧩️asset-cancellation/🟦️.ts";
import { publishedPageUrl } from "@semio-tech/assets/published-page";
import { parseStoredPluginModuleUrlV1, storedPluginModuleUrlV1 } from "@semio-tech/plugin-registry/hub-source/store";
import { meshWorkerTransportUrlV1 } from "./🥽️delivery.ts";
import { MESH_DELIVERY_CATALOG } from "@semio-tech/assets/mesh/catalog";
import { concatenateReferenceImageSource, decodeReferenceImage, referenceImageBitmapForStage, referenceImageSourceDigest, referenceImageSourceDimensions, referenceImageTargetSize, streamReferenceImageBitmapRows } from "../../🖼️reference-image-decode/🟦️.ts";
import { requestPageImageDecode } from "../🖼️page-image-decode/🟦️.ts";
import { BrowserAssetTransportFailure, browserAssetFailureDisposition, browserAssetHttpStatusRetryable, browserAssetNetworkStep, retryBrowserAssetResponse, waitForBrowserAssetRetry } from "../🧩️asset-failure/🟦️.ts";
import { inlineDataInfo, inlineDataPages, type InlineSource } from "./🧬️inline-data/🟦️.ts";
import type { BrowserFrameUiMessage } from "../../🚚️browser-frame-transport/📋️contract/🟦️.ts";

type AssetRequest = {
  readonly available: boolean;
  readonly url?: string;
  readonly inline?: boolean;
  readonly referenceImage?: boolean;
  readonly transportRetry?: boolean;
  readonly responseByteCapacity?: number;
  readonly pageByteCapacity?: number;
};

export function scheduleAssetPump(reportFault: (code: string, detail: string) => void): void {
  if (!assetCancellation.pollAdmitted() || assetPumping || !runtime || closed || closing || failed || quarantined) return;
  setAssetPumping(true);
  setTimeout(() => void pumpAsset(reportFault), 0);
}

async function streamAssetResponse(url: string, referenceImage: boolean, signal: AbortSignal, responseCurrent: () => void): Promise<Uint8Array<ArrayBuffer>[]> {
  const response = await monitoredSuspension("asset-fetch", () => browserAssetNetworkStep(() => fetch(url, { signal })));
  responseCurrent();
  if (!response.ok || !response.body) {
    await response.body?.cancel().catch(() => {});
    throw new BrowserAssetTransportFailure(`asset-fetch-status: ${response.status}`, browserAssetHttpStatusRetryable(response.status));
  }
  const declaredHeader = ownedStep("asset-response-headers", () => response.headers.get("content-length"));
  const declared = declaredHeader === null ? undefined : Number(declaredHeader);
  if (declared !== undefined && (!Number.isSafeInteger(declared) || declared < 0 || declared > ASSET_RESPONSE_BYTE_CAPACITY)) throw new Error("asset-response-length: Content-Length exceeded fixed aggregate credits");
  let reserved = false;
  for (let attempt = 0; attempt < ASSET_SEAL_ATTEMPTS && !reserved; attempt++) {
    responseCurrent();
    reserved = ownedStep("asset-response-reserve", () => runtime!.reserveAssetResponse(declared ?? ASSET_RESPONSE_BYTE_CAPACITY));
    if (!reserved) {
      await macrotask();
      responseCurrent();
    }
  }
  if (!reserved) throw new Error("asset-reserve-busy: the renderer never freed its interaction state for the response credits");
  const reader = ownedStep("asset-stream-reader", () => response.body!.getReader({ mode: "byob" }) as ReadableStreamBYOBReader);
  let received = 0;
  const referenceChunks: Uint8Array<ArrayBuffer>[] = [];
  try {
    for (;;) {
      responseCurrent();
      const pageOwner = ownedStep("asset-page-owner", () => new Uint8Array(ASSET_RESPONSE_PAGE_BYTES));
      const chunk = await monitoredSuspension("asset-stream-read", () => browserAssetNetworkStep(() => reader.read(pageOwner)));
      responseCurrent();
      if (chunk.done) break;
      const bytes = chunk.value;
      if (bytes.byteLength === 0 || bytes.byteLength > ASSET_RESPONSE_PAGE_BYTES) throw new Error("asset-response-page: stream violated fixed BYOB page credits");
      received += bytes.byteLength;
      if (received > (declared ?? ASSET_RESPONSE_BYTE_CAPACITY)) throw new Error("asset-response-overflow: stream exceeded admitted bytes");
      responseCurrent();
      ownedStep("asset-page", () => runtime!.pushAssetResponsePage(bytes));
      if (referenceImage) referenceChunks.push(Uint8Array.from(bytes));
      await macrotask();
      responseCurrent();
    }
  } finally {
    ownedStep("asset-stream-release", () => reader.releaseLock());
  }
  if (declared !== undefined && received !== declared) throw new BrowserAssetTransportFailure("asset-response-short-read: stream ended before declared bytes", true);
  return referenceChunks;
}

async function streamInlineAsset(referenceImage: boolean, responseCurrent: () => void): Promise<Uint8Array<ArrayBuffer>[]> {
  const source: InlineSource = {
    length: ownedStep("inline-source-length", () => runtime!.inlineAssetSourceLength()),
    read: (offset, length) => ownedStep("inline-source-page", () => runtime!.inlineAssetSourcePage(offset, length)),
  };
  let info;
  try { info = inlineDataInfo(source, ASSET_RESPONSE_BYTE_CAPACITY); }
  catch { throw new BrowserAssetTransportFailure("inline asset source was invalid or exceeded credits", false); }
  let reserved = false;
  for (let attempt = 0; attempt < ASSET_SEAL_ATTEMPTS && !reserved; attempt++) {
    responseCurrent();
    reserved = ownedStep("asset-response-reserve", () => runtime!.reserveAssetResponse(info.outputBytes));
    if (!reserved) await macrotask();
  }
  if (!reserved) throw new Error("asset-reserve-busy: the renderer never freed its interaction state for the response credits");
  const pages = inlineDataPages(source, info, ASSET_RESPONSE_PAGE_BYTES);
  const referenceChunks: Uint8Array<ArrayBuffer>[] = [];
  for (;;) {
    responseCurrent();
    let page;
    try { page = pages.next(); }
    catch { throw new BrowserAssetTransportFailure("inline asset source contained invalid base64", false); }
    if (page.done) break;
    ownedStep("asset-page", () => runtime!.pushAssetResponsePage(page.value));
    if (referenceImage) referenceChunks.push(Uint8Array.from(page.value));
    await macrotask();
  }
  return referenceChunks;
}

async function pumpAsset(reportFault: (code: string, detail: string) => void): Promise<void> {
  let activeRequest: AssetRequest | undefined;
  let responseController: AbortController | undefined;
  try {
    if (!runtime || closed || closing || failed || quarantined) return;
    const request = ownedStep("asset-request", () => JSON.parse(runtime!.pollAssetRequest()) as AssetRequest);
    activeRequest = request;
    if (!request.available) return;
    if (!request.url || request.responseByteCapacity !== ASSET_RESPONSE_BYTE_CAPACITY || request.pageByteCapacity !== ASSET_RESPONSE_PAGE_BYTES) {
      throw new Error("asset-request-protocol: request descriptor did not match fixed Worker credits");
    }
    responseController = new AbortController();
    setAssetAbort(responseController);
    const responseCurrent = (): void => assertBrowserAssetResponseContinuation(responseController!, () => ownedStep("asset-response-current", () => runtime!.assetResponseCurrent()));
    const signal = responseController.signal;
    const referenceChunks = request.inline ? await streamInlineAsset(request.referenceImage === true, responseCurrent) : await retryBrowserAssetResponse(
      () => streamAssetResponse(publishedPageUrl(meshWorkerTransportUrlV1(request.url!, MESH_DELIVERY_CATALOG)), request.referenceImage === true, signal, responseCurrent),
      request.transportRetry ? async delayMs => {
        const attempts = ASSET_RESPONSE_BYTE_CAPACITY / ASSET_RESPONSE_PAGE_BYTES + ASSET_SEAL_ATTEMPTS;
        for (let attempt = 0; attempt < attempts; attempt++) {
          responseCurrent();
          if (ownedStep("asset-response-retry", () => runtime!.resetAssetResponseStep())) {
            await monitoredSuspension("asset-transport-retry", () => waitForBrowserAssetRetry(delayMs, signal));
            responseCurrent();
            return;
          }
          await macrotask();
        }
        throw new Error("asset-response-retry: partial response handback did not complete");
      } : undefined,
    );
    if (request.referenceImage) {
      responseCurrent();
      const source = ownedStep("reference-image-source", () => concatenateReferenceImageSource(referenceChunks));
      const dimensions = ownedStep("reference-image-dimensions", () => referenceImageSourceDimensions(source));
      const digest = await monitoredSuspension("reference-image-digest", () => referenceImageSourceDigest(source), suspensionLedger);
      responseCurrent();
      const [width, height] = referenceImageTargetSize(dimensions.width, dimensions.height);
      let stageMode = 0;
      for (let attempt = 0; attempt < ASSET_SEAL_ATTEMPTS && stageMode === 0; attempt++) {
        responseCurrent();
        stageMode = ownedStep("reference-image-begin", () => runtime!.beginReferenceImage(width, height, digest));
        if (stageMode === 0) {
          post({ kind: "wake", lifecycle });
          await macrotask();
          responseCurrent();
        }
      }
      if (stageMode === 0) throw new Error("reference-image-begin-busy");
      if (stageMode !== 1 && stageMode !== 2) throw new Error("reference-image-begin-mode");
      const bitmap = await referenceImageBitmapForStage(
        stageMode,
        () => monitoredSuspension("reference-image-decode", () => decodeReferenceImage(new Blob([source], { type: dimensions.mediaType }), dimensions, () => runtime?.assetResponseCurrent() === true), suspensionLedger),
        () => monitoredSuspension("reference-image-page-decode", () => requestPageImageDecode(source, dimensions), suspensionLedger),
      );
      responseCurrent();
      if (bitmap) {
        try {
          await streamReferenceImageBitmapRows(
            bitmap,
            width,
            height,
            (offset, pixels) => {
              responseCurrent();
              return runtime!.pushReferenceImageRows(offset, pixels);
            },
            () => {
              responseCurrent();
              return true;
            },
            async () => {
              post({ kind: "wake", lifecycle });
              await macrotask();
              responseCurrent();
            },
            (operation) => ownedStep("reference-image-row-strip", operation),
          );
        } finally {
          ownedStep("reference-image-bitmap-close", () => bitmap.close());
        }
      }
      responseCurrent();
      if (!ownedStep("reference-image-seal", () => runtime!.sealReferenceImage())) throw new Error("reference-image-seal-busy");
    }
    let sealed = false;
    for (let attempt = 0; attempt < ASSET_SEAL_ATTEMPTS && !sealed; attempt++) {
      responseCurrent();
      sealed = ownedStep("asset-seal", () => runtime!.sealAssetResponse());
      if (!sealed) {
        await macrotask();
        responseCurrent();
      }
    }
    if (!sealed) throw new Error("asset-seal-busy: the renderer never freed its interaction state for the sealed response");
    frameTurns?.request("assetDecode");
  } catch (error) {
    const disposition = browserAssetFailureDisposition(error, activeRequest?.referenceImage === true);
    if (runtime) {
      try {
        if (activeRequest && disposition === "missing") {
          let rejected = false;
          for (let attempt = 0; attempt < ASSET_SEAL_ATTEMPTS && !rejected; attempt++) {
            rejected = ownedStep("asset-reject", () => runtime!.rejectAssetResponse(error instanceof BrowserAssetTransportFailure && error.retryable));
            if (!rejected) await macrotask();
          }
          if (!rejected) ownedStep("asset-abort", () => runtime!.abortAssetResponse());
        } else ownedStep("asset-abort", () => runtime!.abortAssetResponse());
      } catch {}
    }
    if (activeRequest && disposition === "missing" && !closing && !closed && !failed) post({ kind: "wake", lifecycle });
    if (disposition === "fault" && !closing && !closed) reportFault("asset-stream-fault", error instanceof Error ? error.message : String(error));
  } finally {
    if (assetAbort === responseController) setAssetAbort(undefined);
    setAssetPumping(false);
    if (assetCancellation.releaseReturned()) scheduleAssetPump(reportFault);
  }
}

export function requestHostIo(requestJson: string, bytes: Uint8Array | null, signal?: AbortSignal, retainCancellation = false): Promise<string> {
  if (closed || closing || failed) return Promise.reject(new Error("wgpu-host-io: the frame Worker is closing"));
  if (signal?.aborted) return Promise.reject(signal.reason ?? new DOMException("Aborted", "AbortError"));
  setHostIoSeq(hostIoSeq + (1));
  const requestId = hostIoSeq;
  return new Promise<string>((resolve, reject) => {
    const cleanup = () => signal?.removeEventListener("abort", cancel);
    const cancel = () => {
      const pending = pendingHostIo.delete(requestId);
      if (!pending && !retainCancellation) return;
      cleanup();
      try { scope.postMessage({ kind: "host-io-cancel", lifecycle, requestId }); } catch {}
      if (pending) reject(signal?.reason ?? new DOMException("Aborted", "AbortError"));
    };
    pendingHostIo.set(requestId, { resolve: value => { if (!retainCancellation) cleanup(); resolve(value); }, reject: error => { cleanup(); reject(error); } });
    signal?.addEventListener("abort", cancel, { once: true });
    try {
      const carried = bytes ? new Uint8Array(bytes) : null;
      scope.postMessage({ kind: "host-io", lifecycle, requestId, request: requestJson, bytes: carried }, carried ? [carried.buffer] : []);
    } catch (error) {
      pendingHostIo.delete(requestId);
      cleanup();
      reject(error instanceof Error ? error : new Error(String(error)));
    }
  });
}

/** 🌎️ Acquires the page-owned Hub's verified, content-addressed plugin generation when available. */
export async function acquireHubPluginGeneration(pluginId: string, signal: AbortSignal, admissionId?: string): Promise<{ pluginId: string; generationId: string; bundleSha256: string; programId: string; moduleUrl: string; authorityId?: string } | null> {
  signal.throwIfAborted();
  const raw = await requestHostIo(JSON.stringify(admissionId === undefined ? { op: "plugin-generation-acquire", pluginId } : { op: "plugin-generation-scoped-acquire", pluginId, admissionId }), null, signal);
  signal.throwIfAborted();
  const value = JSON.parse(raw);
  if (value?.available === false) return null;
  if (value?.available !== true || value.pluginId !== pluginId || typeof value.generationId !== "string" || typeof value.bundleSha256 !== "string" || typeof value.programId !== "string" || typeof value.moduleUrl !== "string") throw new Error("plugin-generation.invalid-answer");
  const parsed = parseStoredPluginModuleUrlV1(value.moduleUrl);
  if ((admissionId !== undefined && (value.admissionId !== admissionId || typeof value.authorityId !== "string" || !/^[a-f0-9]{32}$/u.test(value.authorityId))) || !parsed || parsed.generationId !== value.generationId || parsed.bundleSha256 !== value.bundleSha256 || storedPluginModuleUrlV1(parsed.generationId, parsed.bundleSha256, parsed.path) !== value.moduleUrl || new URL(value.moduleUrl, scope.location.href).pathname !== value.moduleUrl) throw new Error("plugin-generation.invalid-answer");
  return { pluginId, generationId: value.generationId, bundleSha256: value.bundleSha256, programId: value.programId, moduleUrl: value.moduleUrl, ...(admissionId === undefined ? {} : { authorityId: value.authorityId }) };
}

export function settleHostIo(message: Extract<BrowserFrameUiMessage, { readonly kind: "host-io-result" }>): void {
  const pending = pendingHostIo.get(message.requestId);
  if (!pending) return;
  pendingHostIo.delete(message.requestId);
  if (message.json === null) pending.reject(new Error(message.detail ?? "wgpu-host-io refused"));
  else pending.resolve(message.json);
}
