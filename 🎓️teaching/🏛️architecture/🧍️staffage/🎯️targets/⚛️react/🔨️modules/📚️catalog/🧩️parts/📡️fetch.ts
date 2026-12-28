/** 📡️ Fetches a revisioned volume part with cancellable transfer progress. */
import type { PartControl, VolumePart } from "./🟦️.ts";

/** 📥️ Reads the JSON wire document from its site-resolved URL. */
export async function fetchVolumePart(url: string, control: PartControl = {}): Promise<VolumePart> {
  control.signal?.throwIfAborted();
  const response = await fetch(url, control.signal === undefined ? {} : { signal: control.signal });
  if (!response.ok || response.body === null) throw new Error(`Volume request failed (${response.status})`);
  const declared = Number(response.headers.get("content-length"));
  const total = response.headers.has("content-encoding") || !Number.isFinite(declared) || declared <= 0 ? 0 : declared;
  const reader = response.body.getReader(), decoder = new TextDecoder();
  let received = 0, text = "";
  try {
    for (;;) {
      control.signal?.throwIfAborted();
      const { done, value } = await reader.read();
      if (done) break;
      received += value.byteLength;
      text += decoder.decode(value, { stream: true });
      if (total > 0) control.progress?.(Math.min(0.99, received / total));
    }
    text += decoder.decode();
    control.signal?.throwIfAborted();
    return JSON.parse(text) as VolumePart;
  } finally {
    reader.releaseLock();
  }
}
