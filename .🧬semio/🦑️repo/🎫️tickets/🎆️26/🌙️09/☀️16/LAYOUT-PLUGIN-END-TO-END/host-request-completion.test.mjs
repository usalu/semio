import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { wireEffectToFriendly } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts";

const cases = JSON.parse(readFileSync(new URL("./host-request-completion.json", import.meta.url), "utf8"));

test("host request completion preserves exact identity and disposition across JSON", () => {
  for (const fixture of cases) {
    const effect = wireEffectToFriendly({ tag: "host-request-completion-ack", val: { req: BigInt(fixture.req), accepted: fixture.accepted } }, () => assert.fail("scalar effect decoded a packet"));
    assert.deepEqual(JSON.parse(JSON.stringify(effect)), { hostRequestCompletionAck: fixture });
  }
});

test("original abandon preserves both exact request identities", () => {
  const val = { req: 18446744073709551615n, openReq: 9007199254740993n };
  const effect = wireEffectToFriendly({ tag: "document-original-abandon", val }, () => assert.fail("scalar effect decoded a packet"));
  assert.deepEqual(JSON.parse(JSON.stringify(effect)), { documentOriginalAbandon: { req: String(val.req), openReq: String(val.openReq) } });
  for (const openReq of [0n, val.req, Number(val.openReq)]) {
    assert.throws(() => wireEffectToFriendly({ tag: "document-original-abandon", val: { ...val, openReq } }, () => null));
  }
});

test("inexact and invalid completion fields are refused", () => {
  for (const val of [{ req: 0n, accepted: true }, { req: 2n ** 64n, accepted: true }, { req: Number.MAX_SAFE_INTEGER + 2, accepted: true }, { req: 1n, accepted: "false" }]) {
    assert.throws(() => wireEffectToFriendly({ tag: "host-request-completion-ack", val }, () => null));
  }
});
