import { useLayoutEffect, useMemo } from "../⚛️react-port/🟦️.ts";
import { requestBrowserFileSelectionV1 } from "../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";

/** 📂 Own pending image and file reads for one editor. A cancelled read never publishes a late result. */
export function useEditorFileReads() {
  const reads = useMemo(() => {
    const pending = new Set<FileReader>();
    const choosers = new Set<AbortController>();
    const cancel = () => {
      for (const chooser of choosers) chooser.abort();
      choosers.clear();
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
    const pick = (accept: string, receive: (data: string) => void) => {
      const chooser = new AbortController();
      choosers.add(chooser);
      void requestBrowserFileSelectionV1(accept, false, chooser.signal).then(([file]) => {
        if (choosers.delete(chooser) && file !== undefined) read(file, receive);
      });
    };
    return { read, pick, cancel };
  }, []);
  useLayoutEffect(() => reads.cancel, [reads]);
  return reads;
}
