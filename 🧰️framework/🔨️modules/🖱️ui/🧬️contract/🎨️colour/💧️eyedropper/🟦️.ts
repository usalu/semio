/** 💧️ The screen eyedropper behind an interface: the browser `EyeDropper` where it exists, nothing where it does not.
 *
 * <https://wicg.github.io/eyedropper-api/>
 */

/** 💧️ What one pick ended in; `cancelled` is Escape or the abort signal, `refused` is the host saying no. */
export type EyedropperResult = { readonly status: "picked"; readonly value: string } | { readonly status: "cancelled" } | { readonly status: "refused" };

/** 💧️ Picks one colour anywhere on the screen as `#rrggbb`. */
export interface Eyedropper {
  pick(signal: AbortSignal): Promise<EyedropperResult>;
}

type ScreenDropper = new () => { open(options: { signal: AbortSignal }): Promise<{ sRGBHex?: unknown }> };

/** 🔌️ The eyedropper of `host`, or `null` when it has none: a picker then shows no button. */
export function screenEyedropper(host: object = globalThis): Eyedropper | null {
  const Dropper = (host as { EyeDropper?: unknown }).EyeDropper;
  if (typeof Dropper !== "function") return null;
  return {
    async pick(signal) {
      if (signal.aborted) return { status: "cancelled" };
      try {
        const { sRGBHex } = await new (Dropper as ScreenDropper)().open({ signal });
        const value = typeof sRGBHex === "string" ? sRGBHex.toLowerCase() : "";
        return /^#[0-9a-f]{6}$/.test(value) ? { status: "picked", value } : { status: "refused" };
      } catch (error) {
        return { status: (error as { name?: unknown } | null)?.name === "AbortError" ? "cancelled" : "refused" };
      }
    },
  };
}
