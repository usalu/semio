import {readFileSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
import Ajv from "ajv/dist/2020";
import schema from "./browser-retained-serve-schema.json" with {type:"json"};
import fixture from "./browser-retained-serve-fixture.json" with {type:"json"};
const expected=fixture.expected,root=join(process.cwd(),".cache/b/p/m/c",expected.cut,"browser/prototype/modules"),completionBytes=readFileSync(join(root,".c/🏬️bim/completion.json")),byteReceipt=readFileSync(join(root,".r/🏬️bim/receipt.json")),component=JSON.parse(readFileSync(join(root,"🏬️bim/🧾️receipt.json"),"utf8")),completion=JSON.parse(completionBytes.toString()),browser=JSON.parse(byteReceipt.toString());
const sha=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex");assert.ok(new Ajv({strict:false}).validate(schema,expected));assert.equal(completion.sourceCutDigest,expected.cut);assert.equal(completion.plugin,expected.plugin);assert.equal(completion.package,expected.package);assert.equal(completion.browserReceiptSha256,expected.browserReceiptSha256);assert.equal(sha(byteReceipt),expected.browserReceiptSha256);assert.equal(component.wasmSha256,expected.componentSha256);assert.equal(browser.identity.sourceCutDigest,expected.cut);assert.equal(browser.identity.package,expected.package);assert.equal(browser.identity.provenanceSha256,component.provenanceSha256);console.log(JSON.stringify({completionSha256:sha(completionBytes),browserReceiptSha256:sha(byteReceipt),componentSha256:component.wasmSha256}));
