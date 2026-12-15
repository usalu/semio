import{mkdtempSync}from"node:fs";
import{join}from"node:path";
import{fixtureCaptureV1,fixtureLoaderV1}from"../../../../../../🏛️sealed/🧪️tests/🧫️fixtures/🟦️.ts";
import{sealedEntryOfV1,sealedHashV1,sealedPolicyV1,writeSealedFileV1}from"../../../../../../🏛️sealed/🟦️.ts";
import{acquirePartitionGroupV1,partitionDigestVariableV1,partitionGroupDigestV1,partitionGroupV1,partitionRootVariableV1,releasePartitionPinV1}from"../../../../../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";

/** 📌️ The pin a sealed front door would hand a command whose kernel is `entry`: a private store that holds a real capture of the entry (its source closure below `root`, with the loader that runs it) next to a door, and the environment that names the pin, so the command runs the entry from the snapshot its pin holds and from nothing else.
 * @see ../../../../../../🏛️sealed/📥️execution/🟦️.ts the command that resolves the pin, ../../../../../../🏛️sealed/📍️establish/🟦️.ts where a front door establishes it */
export async function pinnedEntryFixtureV1(root:string,entry:string,base:string,installed=false):Promise<Readonly<{store:string;environment:Readonly<Record<string,string>>;release():void}>>{
 const store=mkdtempSync(join(base,"pin-store-")),doorKey="pin-fixture/door.mjs",tree={files:[],directories:[],listings:[],absent:[]};
 const install=(key:string,text:string,loader:string)=>{
  const sealed=sealedEntryOfV1(store,key),digest=sealedHashV1(text),loaderDigest=sealedHashV1(loader),value={version:1 as const,entry:key,digest,loader:loaderDigest,bytes:Buffer.byteLength(text),files:1,promotedAtMs:1,previous:[]};
  writeSealedFileV1(sealed.snapshot(digest),text);writeSealedFileV1(sealed.loader(loaderDigest),loader);
  writeSealedFileV1(sealed.receipt(digest),JSON.stringify({version:1,entry:key,digest,loader:loaderDigest,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree}));
  writeSealedFileV1(sealed.pointer,JSON.stringify(value));return value;
 };
 const captured=await fixtureCaptureV1(root,entry,undefined,join(store,"memo.json"),installed)(new AbortController().signal);
 const door=install(doorKey,JSON.stringify({door:true}),fixtureLoaderV1),kernel=install(entry,JSON.stringify(captured.snapshot),fixtureLoaderV1),group=partitionGroupV1(door,[kernel]);
 const admission=acquirePartitionGroupV1(store,doorKey,[entry],group,sealedPolicyV1);
 if(!admission.committed)throw Error("The pin fixture could not commit its group");
 return{store,environment:{SEMIO_SEALED_PARTITION_PIN:admission.token,[partitionRootVariableV1]:store,[partitionDigestVariableV1]:partitionGroupDigestV1(admission.group),SEMIO_SEALED_DOOR_DIGEST:door.digest},release:()=>{releasePartitionPinV1(store,admission.token,sealedPolicyV1);}};
}
