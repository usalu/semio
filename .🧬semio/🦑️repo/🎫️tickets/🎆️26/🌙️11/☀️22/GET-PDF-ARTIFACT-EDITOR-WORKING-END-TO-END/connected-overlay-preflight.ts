/** 🪟️ Checks the retained catalog's projected and actual source overlay before native producers start. */
export async function preflightConnectedOverlayV1(retained: boolean, rows: () => Promise<void>, overlay: () => Promise<void>): Promise<void> {
 if (!retained) return;
 await rows();
 await overlay();
}
