/** 🌳️ Reads the paths named by a deployed storage worker. */
export function readReleaseTreeReply(value: unknown): string[] | null {
  if (!Array.isArray(value) || value.length < 2 || value.at(-1) !== "semio.startup-cancel") return null;
  const paths: unknown[] = value.slice(0, -1);
  if (!paths.every((path): path is string => typeof path === "string" && /^\/[^/\\]+\.[0-9a-f]{16}\/$/u.test(path))) return null;
  return new Set(paths).size === paths.length ? paths : null;
}
