/** 💡️ Bitmap solve inference — derived from the persisted problem, never stored on it. */
export interface BitmapInferenceCommit {
  /** 🎨️ Base64 of one palette index per output pixel, row-major. Empty on a contradiction. */
  pixels: Uint8Array;
  contradiction: boolean;
  /** 🎰️ Per-output-cell prior Shannon entropy, row-major. */
  entropy: number[];
  /** 👁️ Only in a partial result: one byte per pixel, one where the pixel is decided. */
  decided?: Uint8Array;
}
