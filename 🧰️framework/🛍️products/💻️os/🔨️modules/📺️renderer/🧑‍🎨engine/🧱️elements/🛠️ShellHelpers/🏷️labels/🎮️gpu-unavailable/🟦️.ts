/** 🎮️ The one typed fault for a missing or refused graphics device (no `navigator.gpu`, no adapter, no WebGL context), its English and German text, and the probe and classifier every viewer host shares.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | labels}; the fault boundary and the viewer hosts import it directly.
 */

import { localeLanguageV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { SemioFaultError, type Fault } from "@semio-tech/framework";

export const GPU_UNAVAILABLE_FAULT_CODE = "gpu.unavailable";

type FrozenText = { readonly en: string; readonly de: string };

const TITLE: FrozenText = { en: "No graphics device available", de: "Kein Grafikgerät verfügbar" };
const ADVICE: FrozenText = {
  en: "This view needs the graphics card (WebGPU or WebGL). Switch on hardware acceleration in the browser's settings, or use another browser. Your document is not affected: the document tree and the export still work.",
  de: "Diese Ansicht benötigt die Grafikkarte (WebGPU oder WebGL). Schalte die Hardwarebeschleunigung in den Browsereinstellungen ein oder verwende einen anderen Browser. Dein Dokument ist nicht betroffen: Dokumentbaum und Export funktionieren weiterhin.",
};

/** 🌐️ Title and advice in `locale`; while no language is selected both languages are shown, none is assumed. */
export function gpuUnavailableTextV1(locale: string): { readonly title: string; readonly advice: string } {
  const language = localeLanguageV1(locale);
  if (language === "en" || language === "de") return { title: TITLE[language], advice: ADVICE[language] };
  return { title: `${TITLE.en} / ${TITLE.de}`, advice: `${ADVICE.en} ${ADVICE.de}` };
}

/** 🧯️ The typed fault; `detail` is the raw text of the underlying failure. */
export function gpuUnavailableFaultV1(detail: string): Fault {
  return { origin: "renderer", code: GPU_UNAVAILABLE_FAULT_CODE, severity: "error", message: detail, scope: {}, retryable: false };
}

const GPU_FAILURE = /no webgpu adapter|no available adapters|navigator\.gpu|webgpu (is )?(not|un)available|webgl context/i;

/** 🔎️ The `gpu.unavailable` fault for a graphics-device failure, or `null` for any other failure. */
export function gpuFailureOfV1(error: unknown): Fault | null {
  if (error instanceof SemioFaultError) return error.fault.code === GPU_UNAVAILABLE_FAULT_CODE ? error.fault : null;
  const message = error instanceof Error ? error.message : String(error);
  return GPU_FAILURE.test(message) ? gpuUnavailableFaultV1(message) : null;
}

/** 🩺️ Asks the browser's WebGPU entry for an adapter; the fault when there is no entry, no adapter or the request is refused. */
export async function probeGpuAvailabilityV1(gpu: { readonly requestAdapter?: () => Promise<unknown> } | undefined): Promise<Fault | null> {
  if (!gpu || typeof gpu.requestAdapter !== "function") return gpuUnavailableFaultV1("`navigator.gpu` is undefined");
  try {
    return (await gpu.requestAdapter()) ? null : gpuUnavailableFaultV1("no WebGPU adapter");
  } catch (error) {
    return gpuUnavailableFaultV1(error instanceof Error ? error.message : String(error));
  }
}
