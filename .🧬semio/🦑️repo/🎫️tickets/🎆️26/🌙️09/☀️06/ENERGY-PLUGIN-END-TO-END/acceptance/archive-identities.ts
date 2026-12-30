/** 🗝️ Selects exactly one recovery link from the explicitly named storage namespace. */
export function selectArchiveLink(paths: readonly string[], origin: string, id: string, uri: string | null): string | null {
  const matches = paths.filter(path => {
    const url = new URL(path, origin), params = url.searchParams;
    return url.origin === origin && url.pathname === "/semio-documents/raw" && params.get("documentId") === id && (uri === null ? params.get("store") === "browser" && !params.has("uri") : !params.has("store") && params.get("uri") === uri);
  });
  return matches.length === 1 ? matches[0]! : null;
}
