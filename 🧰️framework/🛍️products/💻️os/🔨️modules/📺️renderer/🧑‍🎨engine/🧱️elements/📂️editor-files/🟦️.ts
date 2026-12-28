import { useLayoutEffect, useMemo } from "../⚛️react-port/🟦️.ts";

/** 📂 Own pending image and file reads for one editor. A cancelled read never publishes a late result. */
export function useEditorFileReads() {
  const reads = useMemo(() => {
    const pending = new Set<FileReader>();
    const cancel = () => {
      for (const reader of pending) {
        pending.delete(reader);
        reader.abort();
      }
    };
    const read = (file: File, accept: (data: string) => void, reject?: () => void) => {
      const reader = new FileReader();
      pending.add(reader);
      reader.onload = () => {
        if (!pending.delete(reader)) return;
        if (typeof reader.result === "string") accept(reader.result);
        else reject?.();
      };
      reader.onerror = () => {
        if (pending.delete(reader)) reject?.();
      };
      reader.readAsDataURL(file);
    };
    return { read, cancel };
  }, []);
  useLayoutEffect(() => reads.cancel, [reads]);
  return reads;
}
