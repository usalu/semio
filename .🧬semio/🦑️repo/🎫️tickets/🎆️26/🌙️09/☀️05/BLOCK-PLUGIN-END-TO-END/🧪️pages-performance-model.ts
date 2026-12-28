export type AssetKind = "js" | "wasm" | "glb" | "packed";
export function assetKind(origin: string, value: string): AssetKind | null {
  let url: URL;
  try { url = new URL(value); } catch { return null; }
  if (url.origin !== origin) return null;
  if (/\.wasm(?:\.gz\.bin)?$/u.test(url.pathname)) return "wasm";
  if (/\.m?js$/u.test(url.pathname)) return "js";
  if (/\.glb$/u.test(url.pathname)) return "glb";
  if (/\.gzpart$/u.test(url.pathname)) return "packed";
  return null;
}
export function totals(rows: ReadonlyArray<{ kind: AssetKind; bytes: number }>) {
  return Object.fromEntries((["js", "wasm", "glb", "packed"] as const).map(kind => [kind, { requests: rows.filter(row => row.kind === kind).length, encodedTransferBytes: rows.filter(row => row.kind === kind).reduce((sum, row) => sum + row.bytes, 0) }]));
}
