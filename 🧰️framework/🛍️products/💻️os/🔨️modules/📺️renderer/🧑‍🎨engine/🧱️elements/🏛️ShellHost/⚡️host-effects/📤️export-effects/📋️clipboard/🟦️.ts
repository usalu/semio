/** 📋️ Delivers an image and offers a fresh clipboard gesture after browser denial. */
import type { OpenWithPromptHostV1 } from "../../../🧭️open-with/🟦️.tsx";
import { localizedLabelTextV1 } from "../../../📣️replay-refusal/🟦️.ts";
import { mediaClipboardNoticeTextV1, writeClipboardImageV1 } from "../../../../🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts";

/** 🖼️ Copies the rendered image, keeping its retry bound to the export owner and cancellation. */
export async function copyIconClipboardV1(png: Uint8Array, svg: string, signal: AbortSignal, current: () => boolean, locale: () => string, prompts: Pick<OpenWithPromptHostV1, "request" | "snapshot">): Promise<void> {
  const active = () => !signal.aborted && current();
  const cancelled = () => new DOMException("Copy cancelled", "AbortError");
  if (!active()) throw cancelled();
  const image = png.slice();
  const outcome = await writeClipboardImageV1(image, svg);
  if (!active()) throw cancelled();
  if (outcome === "written") return;
  if (outcome !== "copy-denied" || prompts.snapshot() !== null) throw new Error(mediaClipboardNoticeTextV1(outcome, locale()));
  const text = (en: string, de: string) => localizedLabelTextV1({ en, de }, locale());
  let retry: ReturnType<typeof writeClipboardImageV1> | undefined;
  const controller = new AbortController();
  const abort = () => controller.abort();
  signal.addEventListener("abort", abort, { once: true });
  const interval = setInterval(() => { if (!active()) abort(); }, 100);
  try {
    const choice = await prompts.request({
      name: "", options: [], signal: controller.signal,
      text: { title: text("Image ready to copy", "Bild zum Kopieren bereit"), body: text("Copy the rendered image to the clipboard.", "Das gerenderte Bild in die Zwischenablage kopieren."), submit: text("Copy image", "Bild kopieren"), cancel: text("Cancel", "Abbrechen") },
      onChoose: () => { if (active()) retry = writeClipboardImageV1(image, svg); },
    });
    if (choice === null || !active() || retry === undefined) throw cancelled();
    const result = await retry;
    if (!active()) throw cancelled();
    if (result !== "written") throw new Error(mediaClipboardNoticeTextV1(result, locale()));
  } finally {
    clearInterval(interval);
    signal.removeEventListener("abort", abort);
    controller.abort();
  }
}
