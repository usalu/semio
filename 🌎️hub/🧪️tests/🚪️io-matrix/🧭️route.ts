/** 🧭️ Chooses the local authenticated route only when no external endpoint is supplied. */
export function localIoMatrixRouteV1(segments: readonly string[]): boolean {
  const local = segments.includes("--local-hub");
  const serve = segments.indexOf("--serve");
  if (local && (serve !== -1 || segments.includes("--hub"))) throw new Error("--local-hub cannot be combined with --serve or --hub");
  if (!local && (serve === -1 || !segments[serve + 1] || segments[serve + 1]!.startsWith("--"))) throw new Error("--serve requires a URL");
  return local;
}

/** 🧩️ Resolves the offered dialect to its actual catalog editor, including hosted kinds. */
export function localHubKindKeyV1(value: string, programs: readonly Readonly<{ pluginId: string; appId: string }>[]): string | null {
  const dialect = (JSON.parse(value) as { dialect?: { artifactKind?: string; standard?: string; subset?: string } }).dialect;
  if (!dialect?.artifactKind || !dialect.standard || !dialect.subset) return null;
  const appId = `${dialect.artifactKind}@${dialect.standard}/${dialect.subset}#editor`;
  const matches = programs.filter(program => program.appId === appId);
  const kind = /^s\.[^.]+\.([^@]+)$/u.exec(dialect.artifactKind)?.[1];
  if (matches.length !== 1 || !kind) return null;
  return `${matches[0]!.pluginId}/${kind}${dialect.subset === "*" ? "" : `/${dialect.subset}`}`;
}
