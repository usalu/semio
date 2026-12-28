import { posix, resolve } from "node:path";
import { statSync } from "node:fs";
import { artifactFiles } from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";

/** 🛡️ Identifies source-owned extension files through canonical and Vite filesystem routes. */
export function extensionRouteTargetV1(url: string, options: { readonly extensionRoute: string; readonly moduleRoute: string; readonly installRoot: string; readonly moduleRoot: string; readonly sourceModuleRoot?: string; readonly playRoot?: string; readonly directories: ReadonlyMap<string, string>; readonly packageDirectory?: string }): { readonly id: string; readonly kind: "installed" | "module" | "source" } | { readonly kind: "package"; readonly directory: string; readonly hash: string } | null {
  let path = url.split("?", 1)[0]!;
  for (let count = 0; count < 3; count++) { let next: string; try { next = decodeURIComponent(path); } catch { break; } if (next === path) break; path = next; }
  if (path.includes("\0")) throw Error("Invalid extension route encoding");
  path = posix.normalize(path.replaceAll("\\", "/"));
  while (path.startsWith("/@id/")) path = path.slice("/@id".length);
  const candidate = (value: string, base: string, kind: "installed" | "module" | "source") => {
    if (!value.startsWith(base + "/")) return null;
    const id = options.directories.get(value.slice(base.length + 1).split("/", 1)[0]!);
    return id ? { id, kind } : null;
  };
  const packageTarget = (value: string, base: string) => {
    if (!options.packageDirectory) return null;
    const prefix = `${base}/${options.packageDirectory}`;
    if (value !== prefix && !value.startsWith(prefix + "/")) return null;
    const [directory = "", hash = "", ...file] = value.slice(prefix.length + 1).split("/");
    return { kind: "package" as const, directory, hash: file.length && file.every(Boolean) && /^[a-f0-9]{64}$/u.test(hash) ? hash : "" };
  };
  const physical = (value: string) => packageTarget(value, resolve(options.installRoot).replaceAll("\\", "/")) ?? candidate(value, resolve(options.installRoot).replaceAll("\\", "/"), "installed") ?? candidate(value, resolve(options.moduleRoot).replaceAll("\\", "/"), "module") ?? (options.sourceModuleRoot && resolve(options.sourceModuleRoot) !== resolve(options.moduleRoot) ? candidate(value, resolve(options.sourceModuleRoot).replaceAll("\\", "/"), "source") : null);
  if (path.startsWith("/@fs/")) {
    let absolute = path.slice("/@fs".length);
    if (/^\/[A-Za-z]:\//u.test(absolute)) absolute = absolute.slice(1);
    return physical(absolute);
  }
  const absolutePath = /^\/[A-Za-z]:\//u.test(path) ? path.slice(1) : path;
  return packageTarget(path, options.extensionRoute) ?? candidate(path, options.extensionRoute, "installed") ?? candidate(path, options.moduleRoute, "module") ?? physical(absolutePath) ?? (options.playRoot ? physical(resolve(options.playRoot, "." + path).replaceAll("\\", "/")) : null);
}
export function extensionRouteOwnerV1(url: string, options: Parameters<typeof extensionRouteTargetV1>[1]): string | null { const target = extensionRouteTargetV1(url, options); return target && target.kind !== "package" ? target.id : null; }

/** 🧵️ Holds readers across response completion and serializes generation publication. */
export function createExtensionPublicationGateV1() {
  let readers = 0, writing = false, revision = 0;
  const queue: { kind: "read" | "write"; grant: () => void }[] = [];
  const drain = (): void => {
    if (writing || readers || !queue.length) return;
    if (queue[0]!.kind === "write") { writing = true; queue.shift()!.grant(); return; }
    while (queue[0]?.kind === "read") { readers++; queue.shift()!.grant(); }
  };
  const read = (): Promise<() => void> => new Promise(resolveRead => {
    const grant = () => { let released = false; resolveRead(() => { if (released) return; released = true; readers--; drain(); }); };
    if (!writing && !queue.length) { readers++; grant(); } else { queue.push({ kind: "read", grant }); drain(); }
  });
  const write = async <T>(work: () => Promise<T>): Promise<T> => {
    await new Promise<void>(resolveWrite => { queue.push({ kind: "write", grant: resolveWrite }); drain(); });
    try { return await work(); } finally { revision++; writing = false; drain(); }
  };
  return { read, write, revision: () => revision };
}

/** 🚧️ Refuses source-owned extension bytes until the matching activation is committed. */
export function createExtensionRouteGuardV1(options: Parameters<typeof extensionRouteOwnerV1>[1], gate: ReturnType<typeof createExtensionPublicationGateV1>, committed: (id: string, kind: "installed" | "module" | "source") => Promise<boolean>, packageCommitted: (directory: string, hash: string) => Promise<boolean> = async () => false) {
  return async (request: { url?: string }, response: { statusCode: number; setHeader(name: string, value: string): void; end(body?: string): void; once(event: string, listener: () => void): unknown }, next: () => void): Promise<void> => {
    let target: ReturnType<typeof extensionRouteTargetV1>;
    try { target = extensionRouteTargetV1(request.url ?? "", options); } catch { response.statusCode = 400; response.end("Invalid path"); return; }
    if (!target) { next(); return; }
    let closed = false, release: (() => void) | undefined;
    const done = () => { closed = true; release?.(); };
    response.once("finish", done); response.once("close", done);
    try {
      release = await gate.read();
      if (closed) { release(); return; }
      const admitted = target.kind === "package" ? !!target.directory && !!target.hash && await packageCommitted(target.directory, target.hash) : await committed(target.id, target.kind);
      if (!admitted) { response.statusCode = 503; response.setHeader("Cache-Control", "no-store"); response.end("Extension generation is not committed"); return; }
      if (closed) { release(); return; }
      next();
    } catch { if (!closed) { response.statusCode = 503; response.setHeader("Cache-Control", "no-store"); response.end("Extension generation is unavailable"); } else release?.(); }
  };
}

/** ♻️ Reuses verification only while the complete generation fingerprint is unchanged. */
export function createCommittedSnapshotCacheV1() {
  const cache = new Map<string, { fingerprint: string; valid: boolean }>();
  const pending = new Map<string, { fingerprint: string; result: Promise<boolean> }>();
  return async (id: string, fingerprint: () => string, verify: () => Promise<boolean>): Promise<boolean> => {
    const before = fingerprint(), known = cache.get(id), running = pending.get(id);
    if (known?.fingerprint === before) return known.valid;
    if (running?.fingerprint === before) return running.result;
    const result = (async () => {
      const valid = await verify();
      if (fingerprint() !== before) { if (cache.get(id)?.fingerprint === before) cache.delete(id); return false; }
      cache.set(id, { fingerprint: before, valid });
      return valid;
    })();
    pending.set(id, { fingerprint: before, result });
    try { return await result; } finally { if (pending.get(id)?.result === result) pending.delete(id); }
  };
}

/** 🧾️ Captures file identities for a bounded immutable publication generation. */
export function extensionSnapshotFingerprintV1(directories: readonly string[], receipts: readonly string[]): string {
  const fact = (path: string): readonly string[] => {
    try { const stat = statSync(path, { bigint: true }); return [path, String(stat.dev), String(stat.ino), String(stat.size), String(stat.mtimeNs), String(stat.ctimeNs)]; }
    catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return [path, "missing"]; throw error; }
  };
  const rows = receipts.map(fact);
  for (const directory of directories) {
    rows.push(fact(directory));
    try { for (const [name, path] of [...artifactFiles(directory)].sort(([a],[b]) => a.localeCompare(b))) rows.push([name, ...fact(path)]); }
    catch (error) { if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error; }
  }
  return JSON.stringify(rows);
}

/** 🔏️ Admits a private publication or an exact shared seed for the committed private package. */
export async function verifyCommittedExtensionV1<T extends { readonly artifactSha256: string }>(owned: T, shared: T | undefined, digest: () => Promise<string | readonly string[]>, installed: (row: T) => Promise<boolean>): Promise<boolean> {
  const value = await digest();
  if (!(typeof value === "string" ? value === owned.artifactSha256 : value.includes(owned.artifactSha256))) return false;
  return await installed(owned) || (shared !== undefined && await installed(shared));
}
