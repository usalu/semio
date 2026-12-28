import type { PicturePainterV1 } from "../🟦️.ts";

/** 🎨️ Draws a picture onto a canvas of the given size; an image element runs no script and loads nothing external. */
export const paintPictureV1: PicturePainterV1 = async ({ type, bytes }, size, signal) => {
  signal.throwIfAborted();
  const image = new Image();
  const url = URL.createObjectURL(new Blob([bytes as Uint8Array<ArrayBuffer>], { type }));
  let abort = () => {};
  const cancelled = new Promise<never>((_, reject) => {
    abort = () => reject(signal.reason);
    signal.addEventListener("abort", abort, { once: true });
  });
  try {
    image.src = url;
    await Promise.race([image.decode(), cancelled]);
    signal.throwIfAborted();
    const canvas = Object.assign(document.createElement("canvas"), size);
    const context = canvas.getContext("2d");
    if (context === null) return null;
    context.drawImage(image, 0, 0, size.width, size.height);
    const encoded = new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, "image/png"));
    const blob = await Promise.race([encoded, cancelled]);
    return blob && new Uint8Array(await Promise.race([blob.arrayBuffer(), cancelled]));
  } finally {
    signal.removeEventListener("abort", abort);
    image.removeAttribute("src");
    URL.revokeObjectURL(url);
  }
};
