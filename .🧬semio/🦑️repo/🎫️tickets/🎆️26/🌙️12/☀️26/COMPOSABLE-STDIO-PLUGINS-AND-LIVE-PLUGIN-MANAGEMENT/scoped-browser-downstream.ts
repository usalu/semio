/** 🧭️ Plans the canonical scoped browser publication and mounted validation commands. */
export function scopedBrowserDownstreamV1(browser?: string): string[][] {
  const claims = "✏️s/🧑‍💻dev/📜️script.ts";
  const channels = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts";
  const catalog = "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts";
  const hub = "🌎️hub/📦️packages/🦀️rust/📜️script.ts";
  return [[claims, "stdio-format-claims"], [channels, "channel-version", "check-descriptors"], [catalog, "generate"], [claims, "stdio-format-claims", "check"], [catalog, "check"], [hub, "live-trusted-catalog-check", "--mounted-all", ...(browser ? ["--browser-executable=" + browser] : [])]];
}
