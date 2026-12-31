/** 🧭 Selects the complete release gate or an alternate browser smoke. */
export function parseRasterBrowserArgs(args: readonly string[]): { folder: string; mode: "release" | "firefox-smoke" | "webkit-smoke" } {
  const [folder, option] = args;
  if (!folder || args.length > 2) throw new Error("Provide a packed Raster site and optional --firefox-smoke or --webkit-smoke");
  if (option === undefined) return { folder, mode: "release" };
  if (option === "--firefox-smoke") return { folder, mode: "firefox-smoke" };
  if (option === "--webkit-smoke") return { folder, mode: "webkit-smoke" };
  throw new Error("Choose --firefox-smoke or --webkit-smoke");
}
