#!/usr/bin/env repo
import assert from "node:assert/strict";
import { realpathSync } from "node:fs";
import { resolve } from "node:path";
import { receiveOrOpenScriptProcessInvocationV1, withIssuedResourceControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withExistingRepositoryStrictCommandLeasesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import { withExistingRepositoryProductsReadV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";

const digest = process.argv[2];
assert.match(digest ?? "", /^[0-9a-f]{64}$/u);
const workspace = realpathSync(process.cwd());

await receiveOrOpenScriptProcessInvocationV1(process.env, "procedural:existing-product-probe", (invocation) =>
  withIssuedResourceControlV1(invocation, "procedural:existing-product-probe", 120_000, async (control) => {
    const checked = await withExistingRepositoryStrictCommandLeasesV1(workspace, invocation, control, () =>
      withExistingRepositoryProductsReadV1(workspace, invocation, control, async (read) => {
        assert.equal(realpathSync(read.root), realpathSync(resolve(workspace, ".cache/b/p/m")));
        console.log(JSON.stringify({ kind: "existing-products-image", root: read.root, digest }));
        await import("./verify-renderer-engine-publications.ts");
        await import("./verify-flow-browser-publication.ts");
        return true;
      }),
    );
    assert.equal(checked, true, "The existing products image and its lease namespace were not available to this invocation.");
  }),
);
