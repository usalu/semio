/** 🧾 Bind the browser's World3d requests to the patched host and candidate inputs. */
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { isAbsolute, relative, resolve, sep } from "node:path";

const world = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost";
export const rendererMarkers = Object.freeze({
  [`${world}/🟦️.tsx`]: "selection.interactive === false ? undefined : handleEmptyClick",
  [`${world}/🧱️instance-layers/🟦️.tsx`]: "selection.interactive !== false && !gumballDragActive",
  [`${world}/🧭️fit-and-presence/🔸️meshes-ref/🟦️.ts`]: "selection.interactive === false ? undefined : onAction",
});
const sha256 = value => createHash("sha256").update(value).digest("hex");
const normalizedJavaScript = value => value.replace(/\bvoid\s+0\b/gu, "undefined").replace(/\s+/gu, "");

/** 📎 Pin candidate source bytes and capture only module URLs the browser already requested. */
export function loadRendererProof(root, manifestPath) {
  if (!manifestPath) return undefined;
  const manifest = readFileSync(manifestPath);
  const manifestSha256 = sha256(manifest);
  const inputs = JSON.parse(manifest.toString("utf8"));
  if (!Object.keys(rendererMarkers).every(source => Object.hasOwn(inputs, source))) {
    throw new Error("Renderer proof manifest is missing module sources");
  }
  const sources = Object.entries(inputs).map(([source, expected]) => {
    const absolute = resolve(root, source);
    if (relative(root, absolute).split(sep).join("/") !== source || isAbsolute(source) || source.startsWith("../") || !/^[a-f0-9]{64}$/.test(expected)) {
      throw new Error(`Invalid renderer proof input: ${source}`);
    }
    return { source, absolute, expected };
  });
  const verifyInputs = () => {
    if (sha256(readFileSync(manifestPath)) !== manifestSha256) throw new Error("Renderer proof manifest changed");
    for (const { source, absolute, expected } of sources) {
      if (sha256(readFileSync(absolute)) !== expected) throw new Error(`Source changed: ${source}`);
    }
  };
  verifyInputs();
  return {
    async capture(previewUrl, resourceUrls, fetchModule = fetch) {
      verifyInputs();
      const { origin } = new URL(previewUrl);
      const urls = resourceUrls.map(value => new URL(value)).filter(url => url.origin === origin);
      const modules = {};
      for (const { source, absolute } of sources) {
        const marker = rendererMarkers[source];
        if (!marker) continue;
        const absoluteUrlPath = absolute.split(sep).join("/").replace(/^\/+/, "");
        const requested = urls.findLast(url => {
          const path = decodeURIComponent(url.pathname);
          return path === `/${source}` || (path.startsWith("/@fs/") && path.replace(/^\/@fs\/+/, "") === absoluteUrlPath);
        });
        if (!requested) throw new Error(`Browser did not request renderer module: ${source}`);
        const response = await fetchModule(requested.href, { cache: "no-store", redirect: "error", signal: AbortSignal.timeout(15000) });
        if (!response.ok || !/(?:java|ecma)script/i.test(response.headers.get("content-type") ?? "")) {
          throw new Error(`Preview did not return JavaScript for: ${source}`);
        }
        const body = Buffer.from(await response.arrayBuffer());
        if (!normalizedJavaScript(body.toString("utf8")).includes(normalizedJavaScript(marker))) {
          throw new Error(`Renderer transform lacks patch signature: ${source}`);
        }
        modules[source] = { url: requested.href, sha256: sha256(body) };
      }
      verifyInputs();
      return { manifestSha256, modules };
    },
  };
}
