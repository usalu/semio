/** 🧭 Selects the standard release gate or the Firefox smoke from command-line arguments. */
export function parseRasterBrowserArgs(args: readonly string[]): { folder: string; mode: "release" | "firefox-smoke" } {
  if (!args[0] || args.length > 2 || (args[1] !== undefined && args[1] !== "--firefox-smoke")) throw new Error("Provide a packed Raster site and optional --firefox-smoke");
  return { folder: args[0], mode: args[1] === "--firefox-smoke" ? "firefox-smoke" : "release" };
}
