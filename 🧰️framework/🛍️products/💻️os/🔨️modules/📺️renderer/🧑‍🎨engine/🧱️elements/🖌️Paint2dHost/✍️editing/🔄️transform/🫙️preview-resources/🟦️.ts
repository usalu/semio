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
