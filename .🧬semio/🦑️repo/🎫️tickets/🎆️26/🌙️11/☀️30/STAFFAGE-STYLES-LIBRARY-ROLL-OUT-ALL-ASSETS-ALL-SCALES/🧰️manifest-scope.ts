/** 🎯️ Projects manifest rows and available styles onto the requested check scope. */
export function scopeManifest<T extends { entries: readonly { id: string; styles: readonly string[] }[] }>(manifest: T, available: ReadonlyMap<string, readonly string[]>, assets?: readonly string[], styles?: readonly string[]) {
  const selected = (id: string) => id === "realistic" || styles === undefined || styles.includes(id);
  return {
    manifest: { ...manifest, entries: manifest.entries.filter((entry) => assets === undefined || assets.includes(entry.id)).map((entry) => styles === undefined ? entry : { ...entry, styles: entry.styles.filter(selected) }) },
    available: new Map([...available].filter(([id]) => assets === undefined || assets.includes(id)).map(([id, ids]) => [id, ids.filter(selected)])),
  };
}
