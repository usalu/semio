/** 🚪️ IO s.wfc.bitmap (1/✳️any) — the foreign hops this subset registers, mirrored for the
 * cross-language oracle: json and txt carry the whole document; the pictures carry the sample on the way in and the solved output on
 * the way out. */
export const BITMAP_IMPORT_STDIO_KINDS = ["stdio.bmp", "stdio.gif", "stdio.jpg", "stdio.json", "stdio.png", "stdio.tiff", "stdio.txt"] as const;
export const BITMAP_EXPORT_STDIO_KINDS = ["stdio.bmp", "stdio.gif", "stdio.jpg", "stdio.json", "stdio.pdf", "stdio.png", "stdio.svg", "stdio.tiff", "stdio.txt"] as const;
export const BITMAP_NATIVE_EXTENSION = "wfcbitmap";
export const BITMAP_NATIVE_LANGUAGE_IDS = ["wfc.bitmap", "wfc.bitmap.op", "wfc.bitmap.pack", "wfc.bitmap.spr"] as const;
