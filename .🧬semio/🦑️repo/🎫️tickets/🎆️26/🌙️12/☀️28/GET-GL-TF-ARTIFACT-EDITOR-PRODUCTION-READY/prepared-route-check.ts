import assert from "node:assert/strict";
import Ajv from "ajv";
import {rootDevPlaygroundRequestV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json" with {type:"json"};
const validate=new Ajv({strict:false}).compile({...schema.$defs.PlaygroundRequest, $defs:schema.$defs});
const cases=[
 {args:["dev","playground","stdio-gltf","react","release","--source-cut"],value:{variant:"stdio-gltf",renderer:"react",profile:"release",sourceCut:true},ok:false},
 {args:["dev","playground","stdio-gltf","react","prototype","--source-cut"],value:{variant:"stdio-gltf",renderer:"react",profile:"prototype",sourceCut:true},ok:false},
 {args:["dev","playground","layout","react","release","--signed-layout-fixture","--source-cut"],value:{variant:"layout",renderer:"react",profile:"release",sourceCut:true,signedLayoutFixture:true},ok:true},
 {args:["dev","playground","stdio-gltf","react","release","--signed-layout-fixture","--source-cut"],value:{variant:"stdio-gltf",renderer:"react",profile:"release",sourceCut:true,signedLayoutFixture:true},ok:false}
];
for(const c of cases){assert.equal(validate(c.value),c.ok);assert.equal(rootDevPlaygroundRequestV1(c.args)!==null,c.ok);console.log(c.args.join(' '),c.ok?'accepted':'refused')}
