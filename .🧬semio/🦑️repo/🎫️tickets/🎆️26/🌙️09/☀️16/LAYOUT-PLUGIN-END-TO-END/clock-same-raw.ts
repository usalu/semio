import { strict as assert } from 'node:assert';

export function verifyCoreReceipts(transpile, published, alternate) {
  const collect = rows => {
    const result = new Map();
    for (const row of rows.filter(row => /\.core(?:[0-9]+)?\.wasm$/.test(row.path))) {
      assert.ok(!result.has(row.path), 'duplicate core');
      assert.match(row.sha256, /^[0-9a-f]{64}$/);
      result.set(row.path, row.sha256);
    }
    assert.ok(result.size, 'no core modules');
    return result;
  };
  const expected = collect(transpile), receipt = collect(published);
  assert.deepEqual([...receipt].sort(), [...expected].sort(), 'published and transpile core receipts differ');
  assert.deepEqual(Object.entries(alternate).sort(), [...expected].sort(), 'alternate core bytes differ');
}

export function selectReplacement(url, mapping) {
  const path = new URL(url, 'http://127.0.0.1').pathname;
  return Object.hasOwn(mapping, path) ? mapping[path] : undefined;
}
