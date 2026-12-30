/** 📦️ Measures the current published generation separately from retained releases. */
export function currentPublicationBytes(manifest: { assetReleases?: readonly string[]; files: readonly { path: string; bytes: number }[] }): number {
  const current = manifest.assetReleases?.at(-1);
  const retained = new Set((manifest.assetReleases ?? []).filter(id => id !== current).map(id => "r/" + id + "/"));
  return manifest.files.reduce((sum, file) => sum + ([...retained].some(prefix => file.path.startsWith(prefix)) ? 0 : file.bytes), 0);
}
