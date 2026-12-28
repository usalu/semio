import schema from "../../🌐️server/🎫️issued-scope/🧬️schema/🔣️.json" with { type: "json" };
import { admitWgpuHubDiscoveryScopeV1, type WgpuHubIssuedScopeV1 } from "../../🌐️browser-host/📇️hub-discovery/🟦️.ts";
const policy = schema.$defs.Policy.const;

/** 🎫️ Reads the issued Hub origin only when the server marked this page. */
export function readIssuedWgpuHubOriginV1(document: Document, location: Location): string | undefined {
  const markers = document.querySelectorAll(`meta[name="${policy.metaName}"]`);
  if (!markers.length) return undefined;
  const origins = document.querySelectorAll(`meta[name="${policy.originMetaName}"]`);
  if (markers.length !== 1 || markers[0]?.getAttribute("content") !== policy.metaValue || origins.length !== 1 || location.protocol !== "http:") throw Error("issued WGPU scope invalid");
  const value = origins[0]?.getAttribute("content") ?? "";
  const url = new URL(value);
  if (url.origin !== value || (url.protocol !== "https:" && !(url.protocol === "http:" && ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname)))) throw Error("issued WGPU hub origin invalid");
  return value;
}

/** 📥️ Reads the bounded same-origin issued scope with cancellation. */
export async function readIssuedWgpuScopeV1(signal: AbortSignal): Promise<WgpuHubIssuedScopeV1 & { hubOrigin: string }> {
  const response = await fetch(policy.endpoint, { method: "GET", credentials: "same-origin", redirect: "error", cache: "no-store", signal });
  if (!response.ok || !response.body) throw Error("issued WGPU scope unavailable");
  const reader = response.body.getReader(), chunks: Uint8Array[] = []; let size = 0;
  try { for (;;) { const row = await reader.read(); if (row.done) break; size += row.value.length; if (size > policy.maximumResponseBytes) throw Error("issued WGPU scope too large"); chunks.push(row.value); } }
  catch (error) { await reader.cancel(); throw error; }
  const bytes = new Uint8Array(size); let offset = 0; for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.length; }
  const value = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
  if (!value || typeof value !== "object" || Object.keys(value).sort().join(",") !== "hubOrigin,pluginIds,revision" || typeof value.revision !== "string" || !value.revision || value.revision.length > 256 || typeof value.hubOrigin !== "string" || !value.hubOrigin || value.hubOrigin.length > 2048) throw Error("issued WGPU scope invalid");
  return { ...admitWgpuHubDiscoveryScopeV1(value), revision: value.revision, hubOrigin: value.hubOrigin };
}
