import assert from "node:assert/strict";

const root = new URL("../../../../../../../", import.meta.url);
const { staticSitePathIsReleasedV1, staticSiteStableRootsV1 } = await import(new URL(
  "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🏷️release/🟦️.ts", root,
));

export async function packedTenderFiles(origin, policy) {
  const request = url => fetch(url, { redirect: "error", signal: AbortSignal.timeout(10000) });
  const result = await request(new URL("semio-site.json", origin));
  assert.ok(result.ok, "Packed site is missing its asset manifest");
  const manifest = await result.json();
  assert.equal(manifest.version, 1);
  assert.match(manifest.release, /^[0-9a-f]{12}$/u);
  const stable = staticSiteStableRootsV1(policy);
  const urlFor = path => {
    const scoped = !stable.has(path.split("/")[0]) || staticSitePathIsReleasedV1(path, policy);
    return new URL(scoped ? "r/" + manifest.release + "/" + path : path, origin);
  };
  const logical = new Map((manifest.files ?? []).map(row => [new URL(row.path, origin).href, row]));
  return {
    fetchAsset: path => request(urlFor(path)),
    async fetchCore(path) {
      const url = urlFor(path);
      const split = logical.get(url.href);
      if (!split) return { response: await request(url), gzip: !path.endsWith(".wasm") };
      assert.ok(split.parts.length > 0, "Split component has no published parts");
      const first = new URL(split.parts[0].path, origin);
      assert.equal(first.origin, origin.origin);
      assert.match(first.pathname, /\/semio-parts\/[0-9a-f]{64}\.gzpart$/u);
      return { response: await request(first), gzip: true };
    },
  };
}
