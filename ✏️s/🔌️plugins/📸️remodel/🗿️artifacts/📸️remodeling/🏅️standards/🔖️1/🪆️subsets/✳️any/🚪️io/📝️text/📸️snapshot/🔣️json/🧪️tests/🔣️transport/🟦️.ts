/** 🧪️ Artifact-owned physical transport corpus and independent oracles. */
import {test,expect,afterAll} from "bun:test";
import Ajv from "ajv";
import {Buffer} from "node:buffer";
import fixture from "./🧫️fixtures/🔣️.json";
import {decodeRemodelingSnapshot,decodeRemodelingComponentAssembly,remodelingSnapshotToJsonText} from "./../../🟦️.ts";
import {defaultRemodelingSnapshot,parseRemodelingSnapshot,parseRemodelingComponentAssembly} from "./../../../../../../🧬️schema/📸️snapshot/🟦️.ts";
import {remodelingArtifactFromSnapshot,remodelingArtifactToSnapshot,REMODELING_SNAPSHOT_FIELDS} from "../../../../../../🧬️schema/🟦️.ts";
import assemblyFixture from "../../../../../../🧬️schema/🧩️component-assembly/🧪️tests/🔗️durable.json";
import artifactSchema from "../../../../../../🧬️schema/🔣️.json";
const oracle=new Ajv({strict:false});
const word=(number:number):bigint=>{const bytes=Buffer.alloc(8);bytes.writeDoubleBE(number);return bytes.readBigUInt64BE()};
test("Remodeling JSON projects canonical defaults and decodes each exact scalar role",()=>{
 const owned=defaultRemodelingSnapshot(),text=remodelingSnapshotToJsonText(owned);
 expect(parseRemodelingSnapshot(decodeRemodelingSnapshot(JSON.parse(text)))).toEqual(owned);
 const changed=decodeRemodelingSnapshot({schema:"remodeling.scene",id:"literal",streams:[{id:"s",syncOffsetMs:fixture.word.number}]});
 expect(changed.streams[0]!.syncOffsetMs.bits).toBe(word(fixture.word.number));
 expect(()=>parseRemodelingSnapshot(JSON.parse(remodelingSnapshotToJsonText(changed)))).toThrow();
 expect(oracle.compile({const:{bits:fixture.word.bits}})(JSON.parse(remodelingSnapshotToJsonText(changed)).streams[0].syncOffsetMs)).toBe(true);
});
afterAll(()=>{});

test("component assembly JSON and owned IEEE transport agree",()=>{
 const schema={ $defs: artifactSchema.$defs, $ref: "#/$defs/RemodelingComponentAssembly" };
 expect(oracle.compile(schema)(assemblyFixture)).toBe(true);
 const owned=decodeRemodelingComponentAssembly(assemblyFixture);
 expect(parseRemodelingComponentAssembly(owned)).toEqual(owned);
 expect(owned.instances[0]!.rotationWxyz.map(value=>value.bits)).toEqual([0x3ff0000000000000n,0n,0n,0n]);
 expect(owned.instances[1]!.translation[0].bits).toBe(0x4000000000000000n);
 expect(()=>parseRemodelingComponentAssembly(assemblyFixture)).toThrow();
 expect(()=>decodeRemodelingComponentAssembly({...assemblyFixture,components:[{}]})).toThrow();
});

test("component assembly survives snapshot JSON transport",()=>{
 expect(oracle.compile(artifactSchema)({schema:"remodeling.scene",id:"assembly",componentAssembly:assemblyFixture})).toBe(true);
 const snapshot=decodeRemodelingSnapshot({schema:"remodeling.scene",id:"assembly",componentAssembly:assemblyFixture});
 expect(snapshot.componentAssembly?.instances.map(item=>item.id)).toEqual(["left","right"]);
 const json=JSON.parse(remodelingSnapshotToJsonText(snapshot));
 expect(json.componentAssembly).toEqual(assemblyFixture);
 expect(decodeRemodelingSnapshot(json).componentAssembly).toEqual(snapshot.componentAssembly);
 const empty=JSON.parse(remodelingSnapshotToJsonText(defaultRemodelingSnapshot()));
 expect(empty.componentAssembly).toBeUndefined();
});

test("artifact projection retains authored reusable components", () => {
  const snapshot = decodeRemodelingSnapshot({ schema: "remodeling.scene", id: "assembly", componentAssembly: assemblyFixture });
  const projected = remodelingArtifactToSnapshot(remodelingArtifactFromSnapshot(snapshot));
  expect(Object.keys(projected)).toEqual([...REMODELING_SNAPSHOT_FIELDS]);
  expect(JSON.parse(remodelingSnapshotToJsonText(projected)).componentAssembly).toEqual(assemblyFixture);
});
