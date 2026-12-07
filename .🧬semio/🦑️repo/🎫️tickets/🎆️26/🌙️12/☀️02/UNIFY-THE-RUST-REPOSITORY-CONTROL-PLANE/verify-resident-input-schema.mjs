/** 🧬️ Verifies the neutral resident worker wire using an independent JSON Schema implementation. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {join} from "node:path";

const [root,actor]=process.argv.slice(2);
const require=createRequire(join(root,"package.json"));
const {Validator}=require("jsonschema");
const validator=new Validator();
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const domain=join(build,"📥️inputs/⌨️command/🏡️resident");
const read=path=>JSON.parse(readFileSync(path,"utf8"));
const schema=read(join(domain,"🧬️schema/🔣️.json"));
const corpus=read(join(domain,"🧪️tests/🔣️.json"));
const projection=read(join(build,"🕸️graph/🔍️projection/📡️worker/🔣️.json")).definitions.Worker.const;
const slice={graph:corpus.graph},source=JSON.stringify(slice);
const request={
 version:1,
 operation:schema.definitions.Worker.const.operation,
 hash:createHash("sha256").update(source).digest("hex"),
 size:Buffer.byteLength(source),
 target:corpus.rows.find(row=>row.accept).target,
 slice,
};
for(const [value,law] of [[slice,schema],[request,schema.definitions.Request]]){
 const validation=validator.validate(value,law);
 assert(validation.valid,validation.errors.join("\n"));
}
const result=spawnSync(actor,[projection.argument],{input:JSON.stringify(request),timeout:5000,encoding:"utf8"});
assert.equal(result.status,0,result.stderr);
assert.deepEqual(JSON.parse(JSON.parse(result.stdout).document),corpus.expected);
console.log("Third-party JSON Schema validation and ordered projection comparison passed");
