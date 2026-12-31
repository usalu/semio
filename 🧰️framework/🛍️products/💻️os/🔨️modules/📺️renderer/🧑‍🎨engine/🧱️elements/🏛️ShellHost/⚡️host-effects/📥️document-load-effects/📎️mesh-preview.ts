import type { SignedOriginalMediaPreview } from "@semio-tech/framework/browser-bundle/action-handoff";
import { verifyModelGlbPreviewV1 } from "../../../🛠️ShellHelpers/🧊️model-file/🟦️.ts";

/** 🪟️ Keeps one transient model preview with the exact pickup owner until cancellation or landing. */
export function requestedMeshPreviewV1(show: ((file: File) => () => void) | undefined, current: () => boolean) {
  let retired = false;
  let opening = false;
  let release: (() => void) | undefined;
  const retire = () => {
    retired = true;
    const pending = release;
    release = undefined;
    try { pending?.(); } catch (error) { console.warn("[os-shell] mesh preview could not be retired", error); }
  };
  return {
    offer(file: File, signal: AbortSignal) {
      if (!show || retired || opening || release || signal.aborted || !current()) return;
      opening = true;
      try {
        const clear = show(file);
        release = () => {
          signal.removeEventListener("abort", retire);
          clear();
        };
        if (retired || signal.aborted || !current()) retire();
        else signal.addEventListener("abort", retire, { once: true });
      } catch (error) {
        console.warn("[os-shell] mesh preview could not be shown", error);
      } finally {
        opening = false;
      }
    },
    retire,
  };
}

/** 🧩️ Assembles one contiguous provisional GLB for this signed picker, leaving import custody with the actor. */
export function signedOriginalMeshPreviewV1(show: (file: File, signal: AbortSignal) => void, current: () => boolean) {
  let bytes: Uint8Array<ArrayBuffer> | undefined;
  let received = 0;
  let source: AbortSignal | undefined;
  let closed = false;
  const retire = () => {
    closed = true;
    bytes = undefined;
    source?.removeEventListener("abort", retire);
    source = undefined;
  };
  return {
    async offer(page: SignedOriginalMediaPreview, signal: AbortSignal) {
      if (closed) return false;
      if (signal.aborted || !current() || page.offset !== received ||
          (bytes !== undefined && (page.extent !== bytes.length || signal !== source))) {
        retire();
        return false;
      }
      if (bytes === undefined) {
        if (page.bytes.length < 20) { retire(); return false; }
        const header = new DataView(Uint8Array.from(page.bytes.slice(0, 20)).buffer);
        const jsonLength = header.getUint32(12, true);
        if (header.getUint32(0, true) !== 0x46546c67 || header.getUint32(4, true) !== 2 ||
            header.getUint32(8, true) !== page.extent || jsonLength === 0 || jsonLength % 4 !== 0 ||
            jsonLength > page.extent - 20 || header.getUint32(16, true) !== 0x4e4f534a) {
          retire();
          return false;
        }
        bytes = new Uint8Array(page.extent);
        source = signal;
        source.addEventListener("abort", retire, { once: true });
      }
      bytes.set(page.bytes, received);
      received += page.bytes.length;
      if (received < bytes.length) return true;
      const file = new File([bytes], "preview.glb", { type: "model/gltf-binary" });
      retire();
      try { await verifyModelGlbPreviewV1(file, signal); } catch { return false; }
      if (signal.aborted || !current()) return false;
      show(file, signal);
      return true;
    },
    retire,
  };
}
