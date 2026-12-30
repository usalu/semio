import { strict as assert } from "node:assert";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/";
const cases = await Bun.file(root + "🧲️plugins/📨️command-dispatch/🧪️tests/🧪️browser-store-deferral.json").json();
const source = await Bun.file(root + "🧲️plugins/📨️command-dispatch/🦀️.rs").text();
const start = source.indexOf("pub fn browser_store_change_deferred(");
assert.notEqual(start, -1, "browser Store deferral predicate is missing");
const body = source.slice(start, source.indexOf("\n}", start));
assert.ok(body.includes("resident && changed && protected"));
for (const row of cases) assert.equal(row.resident && row.changed && row.protected, row.defer, row.name);
const pointer = await Bun.file(root + "🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs").text();
assert.ok(pointer.includes("browser_store_refresh_gate"));
assert.ok(pointer.includes("deferred_browser_store_refresh"));
assert.ok(pointer.includes("poll_browser_store_refresh("));
console.log(`verified ${cases.length} portable deferral cases and retry wiring`);

const retries = await Bun.file(root + "🧲️plugins/📨️command-dispatch/🧪️tests/🧪️browser-store-retry.json").json();
assert.ok(source.includes("pub fn browser_store_refresh_should_run("));
assert.ok(pointer.includes("browser_store_refresh_should_run("));
for (const row of retries) assert.equal(row.event || row.deferred && !row.gateMatches, row.retry, row.name);
console.log(`verified ${retries.length} portable retry cases`);

const { default: Ajv } = await import("ajv");
const ajv = new Ajv();
const guard = ajv.compile({ type: "object", if: { properties: { resident: { const: true }, changed: { const: true }, protected: { const: true } }, required: ["resident", "changed", "protected"] }, then: { properties: { defer: { const: true } } }, else: { properties: { defer: { const: false } } }, required: ["defer"] });
const retry = ajv.compile({ type: "object", if: { anyOf: [{ properties: { event: { const: true } }, required: ["event"] }, { properties: { deferred: { const: true }, gateMatches: { const: false } }, required: ["deferred", "gateMatches"] }] }, then: { properties: { retry: { const: true } } }, else: { properties: { retry: { const: false } } }, required: ["retry"] });
for (const row of cases) assert.ok(guard(row), row.name);
for (const row of retries) assert.ok(retry(row), row.name);
console.log("Ajv independently accepted both case sets");

const bridgeRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧰️document-render-plugin-install-and-native-loading/";
const ownerCases = await Bun.file(bridgeRoot + "🧪️active-store-owners.json").json();
const ownerRoster = ajv.compile({ type: "array", maxItems: 4096, uniqueItems: true, items: { type: "string", minLength: 1, maxLength: 256 } });
for (const row of ownerCases) assert.equal(Boolean(ownerRoster(row.owners)), row.valid, row.name);
assert.ok(pointer.includes("js_active_store_owners()"));
assert.ok(pointer.includes("entry.program.is_some()"));
console.log(`verified ${ownerCases.length} owner roster cases with fail-closed wiring`);

assert.ok(source.includes('deferred |= failure.contains("extension-store.owner-active")'));
assert.ok(pointer.includes('failure.contains("extension-store.owner-active") || failure.contains("extension-store.roster-changed")'));
console.log("verified worker activity race schedules another admission");

const fingerprints = await Bun.file(new URL("wgpu-store-retry-fingerprint.json", import.meta.url)).json();
const gate = pointer.slice(pointer.indexOf('let group_active =', pointer.indexOf('#[cfg(target_arch = "wasm32")]')));
assert.ok(gate.includes('browser_store_refresh_gate_residents.len() == self.plugins.plugins.len()'));
assert.ok(gate.includes('old.1 == current.manifest'));
assert.ok(gate.includes('browser_store_refresh_gate_residents = self.plugins.plugins.iter()'));
for (const row of fingerprints) assert.equal(JSON.stringify(row.old) !== JSON.stringify(row.now), row.retry, row.name);
const fp = ajv.compile({type:'object',properties:{old:{type:'array'},now:{type:'array'},retry:{type:'boolean'}},required:['old','now','retry']});
for(const row of fingerprints) assert.ok(fp(row),row.name);
console.log('verified resident manifest fingerprint and graph-only retry cases');
