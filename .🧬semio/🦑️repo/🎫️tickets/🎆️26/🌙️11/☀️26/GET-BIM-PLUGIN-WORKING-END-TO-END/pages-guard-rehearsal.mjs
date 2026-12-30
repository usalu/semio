import assert from "node:assert/strict";

export function inventory(rows) {
  const paths = new Map(), aliases = new Set();
  for (const { path, bytes, sha256 } of rows) {
    assert.equal(typeof path, "string");
    assert.ok(!/[\\:\u0000-\u001f]/u.test(path) && path.split("/").every(part => part && part !== "." && part !== ".."));
    assert.ok(Number.isSafeInteger(bytes) && bytes >= 0 && /^[a-f0-9]{64}$/u.test(sha256));
    const alias = path.normalize("NFC").toLowerCase();
    assert.ok(!aliases.has(alias), "Aliased inventory path");
    aliases.add(alias); paths.set(path, { bytes, sha256 });
  }
  return paths;
}

export function verifyCheckout(expected, actual) {
  assert.match(expected.head, /^[a-f0-9]{40}$/u);
  assert.equal(actual.head, expected.head, "Checkout HEAD changed");
  const before = inventory(expected.files), now = inventory(actual.files);
  assert.equal(now.size, before.size, "Checkout inventory changed");
  for (const [path, fingerprint] of before) assert.deepEqual(now.get(path), fingerprint, "Checkout changed: " + path);
}

export function verifyRetainedTrees(checkout, candidate, trees) {
  const before = inventory(checkout), incoming = inventory(candidate);
  for (const tree of trees) {
    assert.match(tree, /^\/[^/\\]+\/$/u);
    const prefix = tree.slice(1);
    assert.ok([...before.keys()].some(path => path.startsWith(prefix)), "Retained tree missing");
    for (const [path, fingerprint] of incoming) if (path.startsWith(prefix)) assert.deepEqual(before.get(path), fingerprint, "Retained tree collision: " + path);
  }
}
