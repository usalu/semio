import { strict as assert } from "node:assert";
import { join } from "node:path";
import { repoCacheDirectory } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts";
import { readServiceSession, waitForServiceReady } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🧾️session/🟦️.ts";
import { readWgpuResponseReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🧾️response-receipt/🟦️.ts";

const routes = ["/renderer-modules/wgpu/semio-renderer-wgpu-component.js", "/renderer-modules/wgpu/semio-renderer-wgpu-component_bg.wasm"];
const maximumReceiptBytes = 65536;
type Profile = "prototype" | "release";
type Options = { root: string; pid: number; profile: Profile; rendererSourceDigest: string; requestedUrl?: string };

export function managedServiceRootV1(workspace: string, profile: Profile): string {
 assert.ok(profile === "prototype" || profile === "release", "Explicit WGPU profile required");
 return join(repoCacheDirectory(workspace, "vite", "wgpu", "sourcing", profile), "service");
}

export function managedOwnerV1(profile: Profile, digest: string): string {
 assert.ok((profile === "prototype" || profile === "release") && /^[a-f0-9]{64}$/u.test(digest), "Held WGPU profile and renderer source digest required");
 return `wgpu:sourcing:${profile}:${digest}`;
}

async function responseJsonV1(url: string): Promise<unknown> {
 const response = await fetch(url, { redirect: "error", cache: "no-store", signal: AbortSignal.timeout(3000) });
 assert.ok(response.ok && response.body, "Managed WGPU receipt unavailable");
 const length = response.headers.get("content-length");
 assert.ok(length === null || (/^\d+$/u.test(length) && Number(length) <= maximumReceiptBytes), "Managed WGPU receipt exceeds limit");
 const reader = response.body.getReader(), chunks: Uint8Array[] = []; let size = 0;
 try {
  for (;;) {
   const row = await reader.read(); if (row.done) break;
   size += row.value.length; assert.ok(size <= maximumReceiptBytes, "Managed WGPU receipt exceeds limit"); chunks.push(row.value);
  }
 } finally { await reader.cancel().catch(() => undefined); }
 return JSON.parse(new TextDecoder("utf-8", {fatal:true}).decode(Buffer.concat(chunks)));
}

/** 🔐️ Binds the independent launcher identity to a live renderer receipt before and after each observation. */
export async function openManagedWgpuV1(options: Options) {
 assert.ok(Number.isSafeInteger(options.pid) && options.pid > 1, "Held WGPU launcher PID required");
 const owner = managedOwnerV1(options.profile, options.rendererSourceDigest), session = readServiceSession(options.root, owner, options.pid);
 let baseline: string | undefined, baseUrl: string | undefined;
 const check = async () => {
  const url = await waitForServiceReady(options.root, session, AbortSignal.timeout(4000), 3000);
  if (baseUrl !== undefined) assert.equal(url, baseUrl, "Managed WGPU listener changed");
  if (options.requestedUrl !== undefined) {
   const requested = new URL(options.requestedUrl);
   assert.ok(requested.href === url || requested.href === new URL("?plugin=sourcing", url).href, "Supplied WGPU URL differs from managed listener");
  }
  const receipt = readWgpuResponseReceiptV1(await responseJsonV1(new URL("/__semio/wgpu-renderer", url).href), { session, variant: "sourcing", profile: options.profile });
  assert.deepEqual(receipt.rows.map(row => row.route), routes, "Managed renderer receipt must name exactly the two renderer responses");
  assert.equal(await waitForServiceReady(options.root, session, AbortSignal.timeout(4000), 3000), url, "Managed WGPU listener changed during receipt");
  const encoded = JSON.stringify(receipt);
  if (baseline !== undefined) assert.equal(encoded, baseline, "Managed WGPU renderer receipt changed");
  baseline = encoded; baseUrl = url;
  return { url, session, rendererSourceDigest: options.rendererSourceDigest, artifacts: receipt.rows.map(row => ({url: new URL(row.route, url).href, sha256: row.sha256})) };
 };
 await check();
 return { check };
}
