import assert from "node:assert/strict";
import { LRUCache } from "lru-cache";

const fixture = await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/👁️viewer/🧩️surface/🗃️cache/🧪️tests/scene-cache.json").json();
const cache = new LRUCache<string, string>({ max: 4 });
const compute = async (key: string, value: Promise<string>) => {
  const result = await value;
  return cache.get(key) ?? cache.set(key, result).get(key);
};

cache.set(fixture.warm.key, fixture.warm.value);
const missing = Promise.withResolvers<string>();
const pending = compute(fixture.missing.key, missing.promise);
assert.equal(cache.get(fixture.warm.key), fixture.warm.value);
missing.resolve(fixture.missing.value);
assert.equal(await pending, fixture.missing.value);

const same = Promise.withResolvers<string>();
const other = compute(fixture.race.key, same.promise);
cache.set(fixture.race.key, fixture.race.winner);
same.resolve(fixture.race.newValue);
assert.equal(await other, fixture.race.winner);
console.log("An unrelated cached scene stayed readable, and the first published scene won.");
