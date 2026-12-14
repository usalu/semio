import assert from "node:assert/strict";
import {copyFileSync, mkdtempSync, rmSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath, pathToFileURL} from "node:url";
const {signStableIdentityV1, signatureClassV1} = await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs")).href);
const directory = mkdtempSync(join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "seed-sign-law-"));
try {
    const binary = join(directory, "seed");
    copyFileSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/native-seed-dec13/repo", binary);
    if (process.platform !== "darwin") assert.equal(signStableIdentityV1(binary).state, "unsupported");
    else {
        const signed = signStableIdentityV1(binary);
        assert.equal(signed.state, "signed", signed.reason);
        assert.equal(signatureClassV1(binary), "stable");
        const check = spawnSync("/usr/bin/codesign", ["--verify", "--strict", binary], {encoding: "utf8"});
        assert.equal(check.status, 0, check.stderr);
        assert.equal(signStableIdentityV1(binary).state, "already");
    }
    console.log("The native signing classification and idempotent install agree");
} finally {
    rmSync(directory, {recursive: true, force: true});
}
