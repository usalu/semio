import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "bun:test";
import { JSDOM } from "jsdom";
const fixture = JSON.parse(readFileSync(new URL("./bound-attachment-drop-dec28.json", import.meta.url), "utf8"));

test("a native file drop reaches only its addressed chooser and cannot be reused", async () => {
    const { carryBoundFileDropV1, holdBoundFileDropV1, takeBoundFileDropV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🪪️bound-choice/🟦️.ts");
    const { window } = new JSDOM();
    try {
        const file = new window.File([new Uint8Array([0x89,0x50,0x4e,0x47])], fixture.file, {type:fixture.MIME});
        const transfer = {types:fixture.types,files:[file]};
        const signedIntent = {}, typedAction = {}, ownedEffect = {}, staleOwner = {};
        assert.equal(holdBoundFileDropV1(signedIntent, transfer), true);
        assert.equal(carryBoundFileDropV1(signedIntent, typedAction),true);
        assert.equal(carryBoundFileDropV1(signedIntent, staleOwner),false);
        assert.equal(carryBoundFileDropV1(typedAction, ownedEffect),true);
        assert.equal(takeBoundFileDropV1(staleOwner, fixture.accepted.join(",")).kind,"absent");
        const result = takeBoundFileDropV1(ownedEffect, fixture.accepted.join(","));
        assert.equal(result.kind,"file");
        assert.equal(result.file,file);
        assert.equal(takeBoundFileDropV1(ownedEffect, fixture.accepted.join(",")).kind,"absent");
        assert.equal(holdBoundFileDropV1(signedIntent, transfer),true);
        assert.equal(takeBoundFileDropV1(signedIntent, fixture.refused.join(",")).kind,"refused");
        assert.equal(holdBoundFileDropV1(signedIntent, {types:["text/plain"],files:[file]}),false);
        assert.equal(holdBoundFileDropV1(signedIntent, {types:fixture.types,files:[file,file]}),true);
        assert.equal(takeBoundFileDropV1(signedIntent, fixture.accepted.join(",")).kind,"refused");
    } finally { window.close(); }
});
