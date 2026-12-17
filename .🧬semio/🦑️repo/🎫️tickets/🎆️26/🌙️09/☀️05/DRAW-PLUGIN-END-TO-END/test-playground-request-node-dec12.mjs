import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { registerHooks, stripTypeScriptTypes } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [modulePath, replacement, expected] = process.argv.slice(2);
const original = pathToFileURL(resolve(modulePath)).href;
if (replacement) {
    const bytes = readFileSync(replacement);
    assert.equal(createHash("sha256").update(bytes).digest("hex"), expected);
    registerHooks({
        load(url, context, next) {
            if (url !== original) return next(url, context);
            return { format: "module", source: stripTypeScriptTypes(bytes.toString("utf8"), { mode: "transform" }), shortCircuit: true };
        },
    });
}
const request = await import(original);
const cut = "--source-cut=" + "d".repeat(64);
const args = ["dev", "playground", "cad", "react", "prototype"];
const pin = ["a".repeat(64), "b".repeat(64), "c".repeat(64)].join(":");
assert.deepEqual(request.rootDevPlaygroundPreparedChildV1([...args, "--published-emitter", pin, cut]), [...args, cut]);
assert.equal(request.rootDevPlaygroundRequestV1([...args, cut])?.sourceCutDigest, "d".repeat(64));
console.log("Loaded the exact playground parser and verified retained CAD child projection");
