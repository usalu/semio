import { versionSatisfies } from "@semio-tech/framework";
import { trustedPluginModuleBundleSha256V1, trustedPluginModuleSourceOfEntryV1, type TrustedPluginModuleBundleV1, type TrustedPluginModuleIndexV1 } from "@semio-tech/framework/plugin-module";
import { decodeTrustedPluginModuleBundleV1, validTrustedPluginModulePathV1, validateTrustedPluginModuleIndexV1 } from "../../📦️deployment/🧬️schema/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export type TrustedModuleProxyScopeV1 = Readonly<{ revision: string; pluginIds: readonly string[] }>;
export type ScopedTrustedModuleProxyOptionsV1 = Readonly<{
  hubOrigin: string;
  uiOrigin: string;
  readScope: (signal: AbortSignal) => Promise<TrustedModuleProxyScopeV1 | undefined>;
}>;

type CatalogSnapshot = {
  scope: string;
  projection: string;
  index: TrustedPluginModuleIndexV1;
  bundles: Map<string, TrustedPluginModuleBundleV1>;
};

const policy = schema.$defs.Policy.const;
export const SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 = policy.mount;
const upstreamRoot = "/trusted-catalog/plugin-modules";
const responseHeaders = { "cache-control": "no-store", "x-content-type-options": "nosniff" };
const digestPattern = /^[0-9a-f]{64}$/u;

function origin(value: string, upstream: boolean): string {
  const url = new URL(value);
  const local = ["127.0.0.1", "[::1]", "localhost"].includes(url.hostname);
  const invalidOrigin = value.trim() !== value || url.pathname !== "/" || !!url.username || !!url.password || url.href.includes("?") || url.href.includes("#");
  if (invalidOrigin || (url.protocol !== "https:" && (url.protocol !== "http:" || (upstream && !local)))) throw new Error("invalid module proxy origin");
  return url.origin;
}

function requestTarget(url: URL): { bundle?: string; file?: string } | undefined {
  if (url.href.includes("?") || url.href.includes("#")) return;
  if (url.pathname === policy.mount) return {};
  const [bundle, ...parts] = url.pathname.slice(policy.mount.length + 1).split("/");
  if (!bundle || !digestPattern.test(bundle)) return;
  if (!parts.length) return { bundle };
  try {
    const decoded = parts.map(segment => decodeURIComponent(segment));
    const file = decoded.join("/");
    if (decoded.some((segment, index) => !segment || segment.includes("/") || encodeURIComponent(segment) !== parts[index])) return;
    if (validTrustedPluginModulePathV1(file)) return { bundle, file };
  } catch {
    return;
  }
}

function exactScope(value: unknown): TrustedModuleProxyScopeV1 | undefined {
  if (validateJsonSchemaSubset({ $ref: "#/$defs/Scope" }, value, schema).length) return;
  const scope = value as TrustedModuleProxyScopeV1;
  return { revision: scope.revision, pluginIds: [...scope.pluginIds].sort() };
}

function scopedIndex(index: TrustedPluginModuleIndexV1, scope: TrustedModuleProxyScopeV1): TrustedPluginModuleIndexV1 {
  const ids = new Set(scope.pluginIds);
  const allowed = new Map(index.modules.filter(row => ids.has(row.pluginId)).map(row => [row.pluginId, row]));
  const results = new Map<string, boolean>();
  const eligible = (id: string): boolean => {
    const known = results.get(id);
    if (known !== undefined) return known;
    const row = allowed.get(id);
    if (!row) return false;
    results.set(id, false);
    const valid = row.dependencies.every(edge => {
      const dependency = allowed.get(edge.pluginId);
      return dependency !== undefined && versionSatisfies(dependency.version, edge.version) && eligible(edge.pluginId);
    });
    results.set(id, valid);
    return valid;
  };
  return { ...index, modules: [...allowed.values()].filter(row => eligible(row.pluginId)) };
}

function reject(status: number): Response {
  return new Response(null, { status, headers: responseHeaders });
}

function boundedBody(response: Response, limit: number, signal: AbortSignal, exact = false, onEnd?: () => void): ReadableStream<Uint8Array> {
  const supplied = response.headers.get("content-length");
  if ((exact && supplied !== String(limit)) || (supplied !== null && (!/^\d+$/u.test(supplied) || Number(supplied) > limit)) || !response.body) {
    void response.body?.cancel().catch(() => undefined);
    throw new Error("module proxy response length invalid");
  }
  const reader = response.body.getReader();
  let length = 0;
  let finished = false;
  const finish = (): void => {
    if (finished) return;
    finished = true;
    signal.removeEventListener("abort", abort);
    onEnd?.();
  };
  const cancel = (reason: unknown): void => {
    finish();
    void reader.cancel(reason).catch(() => undefined);
  };
  const abort = (): void => cancel(signal.reason);
  signal.addEventListener("abort", abort, { once: true });
  if (signal.aborted) abort();
  return new ReadableStream<Uint8Array>({
    async pull(controller) {
      try {
        signal.throwIfAborted();
        const { done, value } = await reader.read();
        signal.throwIfAborted();
        if (done) {
          if (exact && length !== limit) throw new Error("module proxy response truncated");
          controller.close();
          finish();
          return;
        }
        length += value.byteLength;
        if (length > limit) throw new Error("module proxy response exceeds its bound");
        controller.enqueue(value);
      } catch (error) {
        controller.error(error);
        cancel(error);
      }
    },
    cancel,
  });
}

/** 🪪️ Serves public Hub module bytes only through an exact issued Play scope. */
export function createScopedTrustedModuleProxyV1(options: ScopedTrustedModuleProxyOptionsV1): (request: Request) => Promise<Response | undefined> {
  const hubOrigin = origin(options.hubOrigin, true);
  const uiOrigin = origin(options.uiOrigin, false);
  let snapshot: CatalogSnapshot | undefined;
  let indexRead = 0;
  let inFlight = 0;
  const upstream = (path: string, signal: AbortSignal) => fetch(hubOrigin + upstreamRoot + path, {
    signal,
    redirect: "error",
    credentials: "omit",
    headers: { "accept-encoding": "identity" },
  });
  const readScope = async (signal: AbortSignal) => exactScope(await options.readScope(signal));
  const readBytes = (response: Response, maximum: number, signal: AbortSignal) => new Response(boundedBody(response, maximum, signal)).arrayBuffer();

  return async request => {
    const url = new URL(request.url);
    if (url.pathname !== policy.mount && !url.pathname.startsWith(policy.mount + "/")) return;
    const target = requestTarget(url);
    const requestOrigin = request.headers.get("origin");
    if (!target || url.origin !== uiOrigin || (requestOrigin !== null && requestOrigin !== uiOrigin) || request.headers.get("sec-fetch-site") === "cross-site") return reject(404);
    if (request.method !== "GET") return reject(405);
    if (inFlight >= policy.maximumRequests) return reject(503);
    inFlight += 1;
    let streaming = false;
    const upstreamLifetime = new AbortController();
    const signal = AbortSignal.any([request.signal, upstreamLifetime.signal, AbortSignal.timeout(policy.deadlineMs)]);
    try {
      const scope = await readScope(signal);
      if (!scope) return reject(404);
      const scopeKey = JSON.stringify(scope);
      const stillIssued = async () => JSON.stringify(await readScope(signal)) === scopeKey;
      const bundleHash = target.bundle;
      if (!bundleHash) {
        const serial = ++indexRead;
        const response = await upstream("", signal);
        if (!response.ok) {
          void response.body?.cancel().catch(() => undefined);
          return reject(503);
        }
        const body = await readBytes(response, policy.maximumIndexBytes, signal);
        const index = scopedIndex(validateTrustedPluginModuleIndexV1(JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(body))), scope);
        const projection = JSON.stringify(index);
        if (!(await stillIssued())) return reject(404);
        if (serial !== indexRead) return reject(503);
        if (snapshot?.scope !== scopeKey || snapshot.projection !== projection) snapshot = { scope: scopeKey, projection, index, bundles: new Map() };
        return new Response(projection, { headers: { ...responseHeaders, "content-type": "application/json" } });
      }

      const accepted = snapshot;
      if (!accepted || accepted.scope !== scopeKey) return reject(404);
      const entry = accepted.index.modules.find(row => row.bundleSha256 === bundleHash);
      if (!entry) return reject(404);
      const file = target.file;
      if (!file) {
        const response = await upstream("/" + bundleHash, signal);
        if (!response.ok) {
          void response.body?.cancel().catch(() => undefined);
          return reject(response.status === 404 ? 404 : 503);
        }
        const bytes = new Uint8Array(await readBytes(response, entry.bundleByteLength, signal));
        if (bytes.byteLength !== entry.bundleByteLength || await trustedPluginModuleBundleSha256V1(bytes) !== bundleHash) return reject(503);
        const bundle = decodeTrustedPluginModuleBundleV1(bytes, trustedPluginModuleSourceOfEntryV1(entry));
        if (bundle.entry !== entry.entry || !(await stillIssued()) || snapshot !== accepted) return reject(404);
        accepted.bundles.set(bundleHash, bundle);
        return new Response(bytes, { headers: { ...responseHeaders, "content-type": "application/json" } });
      }

      const expected = accepted.bundles.get(bundleHash)?.files.find(row => row.path === file);
      if (!expected) return reject(404);
      const response = await upstream("/" + bundleHash + "/" + file.split("/").map(encodeURIComponent).join("/"), signal);
      if (!response.ok || !(await stillIssued()) || snapshot !== accepted) {
        void response.body?.cancel().catch(() => undefined);
        return reject(response.status === 404 || response.ok ? 404 : 503);
      }
      const body = boundedBody(response, expected.byteLength, signal, true, () => { inFlight -= 1; });
      streaming = true;
      return new Response(body, { headers: { ...responseHeaders, "content-type": "application/octet-stream", "content-length": String(expected.byteLength) } });
    } catch {
      return reject(503);
    } finally {
      if (!streaming) {
        upstreamLifetime.abort();
        inFlight -= 1;
      }
    }
  };
}
