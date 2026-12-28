/** 🧩️ Encodes the canvas holding the source pixels left by a selection preview. */
export async function encodeTransformPreviewV1(canvas: Pick<HTMLCanvasElement, "toBlob">, signal: AbortSignal): Promise<Uint8Array | null> {
  if (signal.aborted) return null;
  const cancelled = Promise.withResolvers<null>();
  const abort = () => cancelled.resolve(null);
  signal.addEventListener("abort", abort, { once: true });
  try {
    const encoded = new Promise<Blob | null>(resolve => canvas.toBlob(resolve, "image/png"));
    const blob = await Promise.race([encoded, cancelled.promise]);
    if (blob === null || signal.aborted) return null;
    const bytes = await Promise.race([blob.arrayBuffer(), cancelled.promise]);
    return bytes === null || signal.aborted ? null : new Uint8Array(bytes);
  } finally { signal.removeEventListener("abort", abort); }
}

/** 🎭️ Applies lifted selection coverage in cancellable bounded turns. */
export async function applyLiftCoverageV1(pixels:Uint8ClampedArray,coverage:Uint8Array,signal:AbortSignal,grant=262144,yieldTurn:()=>Promise<void>=()=>new Promise(resolve=>setTimeout(resolve,0))):Promise<boolean> {
  if(!Number.isSafeInteger(grant)||grant<1||pixels.length!==coverage.length*4)throw new Error("Invalid lifted coverage");
  for(let start=0;start<coverage.length;start+=grant){
    if(signal.aborted)return false;
    const end=Math.min(start+grant,coverage.length);
    for(let at=start;at<end;at++)pixels[at*4+3]=Math.round((pixels[at*4+3]!*coverage[at]!)/255);
    if(end<coverage.length)await yieldTurn();
  }
  return !signal.aborted;
}

/** 🖼️ Owns decoded transform previews and releases their native image and canvas storage. */
export function createTransformPreviewResourcesV1() {
  const sources = new Map<string, CanvasImageSource>();
  const remainders = new Map<string, Uint8Array>();
  const releases = new Map<string, () => void>();
  let active = true;
  return {
    sources,
    remainders,
    async add(key: string, decode: () => Promise<ImageBitmap>, split?: (bitmap: ImageBitmap) => Promise<Readonly<{ lifted: HTMLCanvasElement; remainder: Uint8Array }> | null>): Promise<boolean> {
      if (!active || sources.has(key)) return false;
      const bitmap = await decode();
      let retained = false;
      try {
        if (!active) return false;
        if (split) {
          const result = await split(bitmap);
          if (!result) return false;
          if (!active) { result.lifted.width = 0; result.lifted.height = 0; return false; }
          sources.set(key, result.lifted);
          remainders.set(key, result.remainder);
          releases.set(key, () => { result.lifted.width = 0; result.lifted.height = 0; });
        } else {
          sources.set(key, bitmap);
          releases.set(key, () => bitmap.close());
          retained = true;
        }
        return true;
      } finally {
        if (!retained) bitmap.close();
      }
    },
    dispose(): void {
      if (!active) return;
      active = false;
      for (const release of releases.values()) release();
      releases.clear();
      sources.clear();
      remainders.clear();
    },
  };
}
