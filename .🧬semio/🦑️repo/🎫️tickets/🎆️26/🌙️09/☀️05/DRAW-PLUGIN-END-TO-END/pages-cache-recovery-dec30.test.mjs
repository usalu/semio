import assert from "node:assert/strict";
import { createHash, webcrypto } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { gzipSync } from "node:zlib";
import { assertDrawCacheRecoveryV1, drawCacheKeysV1 } from "./pages-cache-recovery-dec30.mjs";

const fixture = JSON.parse(await readFile(new URL("./pages-cache-recovery-dec30.json", import.meta.url), "utf8"));
const plain = Uint8Array.from(fixture.inflated);
const compressed = gzipSync(plain);
const identity = bytes => ({ bytes: bytes.byteLength, sha256: createHash("sha256").update(bytes).digest("hex") });
const inventory = { ...identity(compressed), content: identity(plain) };
const keys = drawCacheKeysV1(inventory, fixture.base);

function browserPort(bytes, navigationEpoch, address) {
  let matches = 0;
  const reads = [];
  const execute = (callback, key, properties) => {
    const run = new Script("(" + callback.toString() + ")").runInNewContext({
      crypto: webcrypto, Uint8Array, performance: { timeOrigin: navigationEpoch },
      document: { documentElement: { dataset: { semioOffline: properties.status } } },
      caches: { open: async name => {
        assert.equal(name, "semio-content-v2");
        return { match: async path => {
          assert(keys.includes(path));
          matches++;
          return properties.present && path === address ? new Response(bytes) : undefined;
        } };
      } },
    });
    return run(key);
  };
  return {
    reads,
    async waitForFunction(test, key, { timeout }) {
      assert.equal(timeout, 60000);
      assert.equal(await execute(test, key, { status: "preparing", present: true }), false);
      assert.equal(matches, 0);
      assert.equal(await execute(test, key, { status: "ready", present: false }), false);
      assert.equal(await execute(test, key, { status: "ready", present: true }), true);
      reads.push("ready");
    },
    async evaluate(test, key) {
      reads.push("body");
      return execute(test, key, { status: "ready", present: true });
    },
  };
}

for (const row of fixture.scenarios) test(`reconnect proof covers ${row.name}`, async () => {
  const damaged = Uint8Array.from(plain);
  damaged[0] ^= 1;
  const bytes = row.representation === "compressed" ? compressed : row.representation === "inflated" ? plain : damaged;
  const address = row.representation === "inflated" && !row.misaddressed ? keys[1] : keys[0];
  const page = browserPort(bytes, row.reload ? fixture.initialEpoch + 1 : fixture.initialEpoch, address);
  const proof = assertDrawCacheRecoveryV1(page, keys, inventory, fixture.initialEpoch);
  if (row.reload) await assert.rejects(proof, /reloaded instead of recovering/);
  else if (row.representation === "damaged") await assert.rejects(proof, /does not match the admitted byte representations/);
  else if (row.misaddressed) await assert.rejects(proof, /does not match its cache address/);
  else assert.deepEqual(await proof, identity(bytes));
  assert.deepEqual(page.reads, ["ready", "body"]);
});
