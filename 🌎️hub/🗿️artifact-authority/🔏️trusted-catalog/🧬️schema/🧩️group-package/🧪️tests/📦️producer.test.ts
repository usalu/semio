import {expect,test} from "bun:test";
import Ajv from "ajv";
import catalog from "../../🔣️.json" with {type:"json"};
import transport from "../../🧩️group-transport/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {buildTrustedBundleGroupedPackageV1,readTrustedBundleGroupedPackageV1} from "../🟦️.ts";

test("grouped package issuance preserves both owner identities and independently verified claims",()=>{
 const {group,pluginModule,releaseWitness,groupOwnerSha256:_owner,groupEvidenceSha256:_evidence,...common}=fixture.package;
 const {$ref:_root,...definitions}=catalog;
 const oracle=new Ajv({strict:true}).addSchema(transport).addSchema(definitions).compile({$ref:catalog.$id+"#/$defs/TrustedBundleGroupedPackageV1"});
 expect(oracle(fixture.package)).toBe(true);
 const current=buildTrustedBundleGroupedPackageV1(common as never,group as never,pluginModule,releaseWitness);
 expect(current).toEqual(fixture.package);
 for(const row of fixture.cases){
  const value=structuredClone(fixture.package) as any;
  let observedModule=pluginModule;
  if(row.mutation==="wrong-owner")value.groupOwnerSha256="1".repeat(64);
  if(row.mutation==="wrong-evidence")value.groupEvidenceSha256="2".repeat(64);
  if(row.mutation==="wrong-plugin")value.pluginId="foreign";
  if(row.mutation==="wrong-group")value.group.sourceCutDigest="3".repeat(64);
  if(row.mutation==="wrong-module")value.pluginModule.sha256="4".repeat(64);
  if(row.mutation==="module-collision"){value.pluginModule.path=group.factories[0]!.componentFile.path.toUpperCase();observedModule=value.pluginModule;}
  if(row.mutation==="representative")value.component=group.factories[0]!.componentFile;
  if(row.mutation==="extra")value.unverified=true;
  const read=()=>readTrustedBundleGroupedPackageV1(value,common as never,group as never,observedModule,releaseWitness);
  if(row.accepted)expect(read()).toEqual(current);else expect(read,row.mutation).toThrow();
 }
 const wrongWitness={...releaseWitness,sha256:"5".repeat(64)};
 expect(()=>readTrustedBundleGroupedPackageV1(current,common as never,group as never,pluginModule,wrongWitness)).toThrow();
 expect(()=>buildTrustedBundleGroupedPackageV1(common as never,group as never,pluginModule,{...releaseWitness,path:pluginModule.path})).toThrow();

 const creationTarget={appId:group.factories[0]!.apps[0]!,artifactKind:"s.doc",artifactSchema:"doc.v1"};
 const editor={...creationTarget,packSchemaHash:"a".repeat(64),surfaceId:creationTarget.appId,windowKindId:"window",parentDialect:{artifactKind:"s.doc",standard:"1.7",subset:"*"},role:"editor",rendererTarget:"wasm",grant:{read:true,write:true,observe:true}};
 const authored={...common,creationTarget,openTargets:[editor]};
 const published=buildTrustedBundleGroupedPackageV1(authored as never,group as never,pluginModule,releaseWitness);
 expect(oracle(published)).toBe(true);
 expect(published.creationTarget).toEqual(creationTarget);
 expect(()=>buildTrustedBundleGroupedPackageV1({...authored,creationTarget:{...creationTarget,artifactSchema:"doc.unverified"}} as never,group as never,pluginModule,releaseWitness)).toThrow("one verified writable target");
 expect(()=>buildTrustedBundleGroupedPackageV1({...authored,openTargets:[editor,{...editor,windowKindId:"alternate"}]} as never,group as never,pluginModule,releaseWitness)).toThrow("one verified writable target");
 expect(Object.isFrozen(current.group.factories[0]!.componentFile)).toBe(true);
});
