import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";

const source = readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts", import.meta.url), "utf8");
const cases = JSON.parse(readFileSync(new URL("./cache-unlink-recovery-cases.json", import.meta.url), "utf8"));
const body = source.match(/^async function unlinkPath\([\s\S]+?^\}/mu)?.[0];
assert.ok(body, "find production unlink recovery");

const create = new Function("process", "unlink", "lstat", "chmod", stripTypeScriptTypes(body) + "\nreturn unlinkPath;");
for (const test of cases) {
    const calls = [];
    const unlink = async () => {
        calls.push("unlink");
        if (calls.length === 1) throw Object.assign(new Error(test.code), { code: test.code });
    };
    const lstat = async () => {
        calls.push("lstat");
        if (test.entry === "gone") throw Object.assign(new Error("gone"), { code: "ENOENT" });
        return { mode: test.mode, isFile: () => test.entry === "file" };
    };
    const chmod = async (_path, mode) => calls.push(`chmod:${mode}`);
    const remove = create({ platform: test.platform }, unlink, lstat, chmod);
    const error = await remove("cache entry").then(() => null, (failure) => failure.code);
    assert.deepEqual({ calls, error }, { calls: test.calls, error: test.error }, JSON.stringify(test));
}
console.log(`Cache unlink recovery matched all ${cases.length} operation sequences.`);
