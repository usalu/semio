import assert from "node:assert/strict";
import { test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import { createExtensionSource, type PluginSourceEvent } from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🔌️plugin-source/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🔌️plugin-source/🧬️schema/📦️extension-snapshot.json";
import fixture from "./extension-snapshot-metadata.json";

test("the browser consumes the same bounded extension snapshot as the schema", async () => {
  const oracle = new Ajv2020().compile(schema);
  const events: PluginSourceEvent[] = [];
  let deliver!: (event: unknown) => void;
  const source = createExtensionSource({
    plugins: [], extensions: [], hosts: [], playgrounds: [],
    moduleUrl: id => "/plugins/" + id,
    extensionModuleUrl: id => "/extensions/" + id,
  }, listener => { deliver = listener; return () => {}; });
  const unsubscribe = source.subscribe(event => events.push(event));
  const snapshot = { kind: "snapshot", epoch: fixture.epoch, revision: 1, extensions: [fixture.row] };
  const notices: unknown[] = [];
  const previous = console.warn;
  console.warn = (...args) => { notices.push(args); };
  try {
    const empty = { ...snapshot, revision: 0, extensions: [] };
    assert.ok(oracle(empty), JSON.stringify(oracle.errors));
    deliver(empty);
    const initial: PluginSourceEvent = { kind: "snapshot", plugins: [] };
    const installed: PluginSourceEvent = { kind: "built", ...fixture.event.plugins[0] };
    assert.ok(oracle(snapshot), JSON.stringify(oracle.errors));
    deliver(snapshot);
    assert.deepEqual(events, [initial, installed]);
    assert.deepEqual(await source.list(), [fixture.available]);
    for (const [index, fields] of fixture.invalid.entries()) {
      const row = { ...fixture.row, ...fields };
      const rejected = { ...snapshot, revision: index + 2, extensions: [row] };
      assert.equal(oracle(rejected), false, JSON.stringify(rejected));
      deliver(rejected);
    }
    assert.equal(notices.length, fixture.invalid.length);
    assert.deepEqual(events, [initial, installed]);
    assert.deepEqual(await source.list(), [fixture.available]);
    deliver({ ...snapshot, revision: fixture.invalid.length + 2, extensions: [] });
    assert.deepEqual(events, [initial, installed, { kind: "removed", pluginId: fixture.row.extensionId }]);
    assert.deepEqual(await source.list(), []);
  } finally {
    console.warn = previous;
    unsubscribe();
  }
});
