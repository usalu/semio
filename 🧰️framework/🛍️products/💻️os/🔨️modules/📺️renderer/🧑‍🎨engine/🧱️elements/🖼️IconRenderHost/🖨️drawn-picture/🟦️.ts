/** 🖨️ The finished picture of a drawing on screen, or `later` while it still renders. */
export type DrawnPictureV1 = Uint8Array | "later";

type PictureOffer = Readonly<{ dataUrl: string | null }>;
const offered = new Map<string, Map<string, PictureOffer>>();

/** 🔓️ Reads the bytes of a data URL, see https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/data. */
export function dataUrlBytesV1(url: string): Uint8Array {
  const comma = url.indexOf(","), payload = url.slice(comma + 1);
  return url.slice(0, comma).endsWith(";base64") ? Uint8Array.from(atob(payload), (letter) => letter.charCodeAt(0)) : new TextEncoder().encode(decodeURIComponent(payload));
}

/** 📤️ Offers what `surface` of a program instance draws; `null` says that it is still rendering. The result withdraws the offer. */
export function offerDrawnPictureV1(instance: string, surface: string, dataUrl: string | null): () => void {
  const surfaces = offered.get(instance) ?? new Map<string, PictureOffer>();
  const offer = { dataUrl };
  offered.set(instance, surfaces.set(surface, offer));
  return () => {
    if (surfaces.get(surface) !== offer) return;
    surfaces.delete(surface);
    if (!surfaces.size && offered.get(instance) === surfaces) offered.delete(instance);
  };
}

/** 📥️ The picture some surface of the program instance shows, or `null` when none draws its document. */
export function drawnPictureV1(instance: string): DrawnPictureV1 | null {
  const surfaces = offered.get(instance);
  if (!surfaces) return null;
  const ready = [...surfaces.values()].find((offer) => offer.dataUrl !== null)?.dataUrl;
  return ready ? dataUrlBytesV1(ready) : "later";
}
