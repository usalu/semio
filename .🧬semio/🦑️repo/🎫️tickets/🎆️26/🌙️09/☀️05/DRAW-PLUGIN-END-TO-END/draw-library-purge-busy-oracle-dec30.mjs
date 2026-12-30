import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { JSDOM } from "jsdom";
const source = await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx", "utf8");
const begin = source.indexOf('  const viewKey = '), end = source.indexOf('\n  const actionClass', begin);
assert(begin >= 0 && end > begin);
const callback = source.slice(begin, end).replace('  const viewKey = (event: React.KeyboardEvent<HTMLElement>) => {', '').replace(/\n  };$/, '');
const invoke = new Function('event', 'purging', 'props', 'focus', 'setPurging', 'busy', callback);
const dom = new JSDOM('<button>Keep</button>');
const cases = JSON.parse(await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧫️fixtures/purge-busy.json", "utf8"));
for (const row of cases) {
  let value = 'document'; const event = new dom.window.KeyboardEvent('keydown', { key: 'Escape', cancelable: true }); event.nativeEvent = event;
  invoke(event, value, {}, { current: null }, next => { value = next; }, row.busy);
  assert.equal(value, row.afterEscape); assert.equal(event.defaultPrevented, true);
}
assert.match(source, /button\("keep"[^\n]*disabled: busy/);
assert.match(source, /button\("trash"[^\n]*disabled: busy/);
dom.window.close(); console.log('Purge confirmation remains open during mutation and Escape works after it settles');
