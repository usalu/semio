/** 🌐 Verifies the neutral published Pages vectors with Fetch responses and Bun hashes. */
import assert from "node:assert/strict";
import { test } from "bun:test";
import contract from "./ifc-published-pages-cases.json";
import { verifyPublishedIfcPages } from "./ifc-published-pages.ts";

const assets = [...contract.paths, "CNAME", ".nojekyll"].map(path => {
  const data = new TextEncoder().encode(path);
  return { path, data, bytes: data.length, sha256: new Bun.CryptoHasher("sha256").update(data).digest("hex") };
});

for (const [id, path, mutation, error] of contract.cases) {
  test(id, async () => {
    const seen: string[] = [];
    const result = verifyPublishedIfcPages(new URL(contract.base), assets, async (url, init) => {
      assert.equal(init.redirect, "manual");
      const asset = assets.find(item => url.href === contract.base + (item.path === "index.html" ? "" : item.path));
      assert.ok(asset && contract.paths.includes(asset.path));
      seen.push(asset.path);
      if (asset.path !== path) return new Response(asset.data);
      switch (mutation) {
        case "substitute": return new Response(asset.data.map((byte, i) => i ? byte : byte ^ 1));
        case "append": return new Response(new Uint8Array([...asset.data, 0]));
        case "truncate": return new Response(asset.data.slice(1));
        case "redirect": return Response.redirect(contract.base + "404.html", 302);
        case "missing": return new Response("", { status: 404 });
        default: throw new Error(mutation);
      }
    });
    if (error) await assert.rejects(result, new RegExp(`${path}:.*${error}`, "i"));
    else {
      assert.deepEqual(await result, contract.paths);
      assert.deepEqual(seen.sort(), contract.paths);
    }
  });
}

test("requires HTTPS and an explicit directory URL before any request", async () => {
  const unexpected = async () => { throw new Error("unexpected request"); };
  for (const base of ["http://pages.example.invalid/", "https://pages.example.invalid/editor", contract.base + "?v=1", contract.base + "#fragment"]) {
    await assert.rejects(verifyPublishedIfcPages(new URL(base), assets, unexpected), /publication URL/);
  }
});
