import type { Locator } from "playwright";

/** 🎮️ Drives the actual GPU loss extension while retaining the original canvas and context. */
export async function losePreviewContext(canvas: Locator) {
  return canvas.evaluateHandle(element => {
    if (!(element instanceof HTMLCanvasElement)) throw new Error("The preview canvas is unavailable");
    const context = element.getContext("webgl2");
    const extension = context?.getExtension("WEBGL_lose_context");
    if (!context || !extension || context.isContextLost()) throw new Error("The preview context cannot simulate a loss");
    let lost = false;
    element.addEventListener("webglcontextlost", () => { lost = true; }, { once: true });
    extension.loseContext();
    return {
      isLost: () => lost && context.isContextLost(),
      restore: () => new Promise<boolean>(resolve => {
        if (!lost || !context.isContextLost() || !element.isConnected) { resolve(false); return; }
        const restore = () => {
          clearTimeout(timer);
          resolve(!context.isContextLost() && element.isConnected);
        };
        const timer = setTimeout(() => {
          element.removeEventListener("webglcontextrestored", restore);
          resolve(false);
        }, 20_000);
        element.addEventListener("webglcontextrestored", restore, { once: true });
        extension.restoreContext();
      }),
    };
  });
}
