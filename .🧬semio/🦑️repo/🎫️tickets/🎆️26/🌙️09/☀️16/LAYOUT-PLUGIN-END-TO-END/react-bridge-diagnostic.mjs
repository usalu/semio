/** 🧪️ Replaces only the observed stale Layout bridge encoder for an isolated diagnostic page. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { actorInputWireSourceV1 } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/📨️actor-input-wire/🟦️.ts";

export async function installBridgeDiagnostic(page, report, checkpoints = false) {
  const expected = "5296aacf6a1a34f0bd93dd7e238f457d0a8287760daed908cb8b46e44f2b7086";
  const digest = value => createHash("sha256").update(value).digest("hex");
  let intercepted = 0;
  await page.route("**/*", async route => {
    const url = new URL(route.request().url());
    if (decodeURIComponent(url.pathname) !== "/🔌️plugin-modules/📏️layout/🌉️bridge.js") return route.continue();
    assert.equal(++intercepted, 1, "exactly one Layout bridge response");
    const response = await route.fetch(); assert.equal(response.status(), 200);
    const original = await response.text();
    assert.equal(digest(original), expected, "observed original bridge hash");
    const startMarker = "const actorInputWire=(function createActorInputWireV1() {";
    const endMarker = "})();\nfunction originalContextBudgetWit";
    const start = original.indexOf(startMarker), end = original.indexOf(endMarker, start);
    assert.ok(start >= 0 && end > start && original.indexOf(startMarker, start + 1) < 0 && original.indexOf(endMarker, end + 1) < 0, "unique codec boundaries");
    const replacement = actorInputWireSourceV1();
    let modified = original.slice(0, start) + replacement + "\nfunction originalContextBudgetWit" + original.slice(end + endMarker.length);
    if (checkpoints) {
      for (const [needle, substitute] of [
        ["call = await this.#guest.reactor.admitActorInput(actorInputWire.encode(value), originalContextBudgetWit(turn));", "console.log('BRIDGE_CHECK admit-start '+JSON.stringify({operation:value.operation,events:value.events?.map(e=>e.kind)})); call = await this.#guest.reactor.admitActorInput(actorInputWire.encode(value), originalContextBudgetWit(turn)); console.log('BRIDGE_CHECK admit-return '+JSON.stringify({ready:call.ready,disposition:call.disposition}));"],
        ["result = await this.#guest.reactor.poll(originalContextBudgetWit(turn));", "console.log('BRIDGE_CHECK poll-start'); result = await this.#guest.reactor.poll(originalContextBudgetWit(turn)); console.log('BRIDGE_CHECK poll-return');"],
      ]) { assert.equal(modified.split(needle).length, 2, "unique diagnostic checkpoint"); modified = modified.replace(needle, substitute); }
    }
    assert.notEqual(digest(modified), expected, "encoder changes response bytes");
    report.bridgeDiagnostic = { originalSha256: expected, replacementSha256: digest(replacement), responseSha256: digest(modified), intercepted: 1, canonical: false };
    await route.fulfill({ response, body: modified });
  });
}
