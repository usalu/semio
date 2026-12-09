import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {expiredHorizonV1,expiredTombstoneV1,formatHlcV1,readNewestSnapshotV1,reclaimStagingV1,storeBlobV1,streamMembersV1,writeSnapshotV1,type FleetManifestEntryV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";

const work=mkdtempSync(join(tmpdir(),"golden-blobs-")),store=join(work,"store"),origin="alpha";
const contents=["hello","","ü ✓ binary\u0000\u0001",  "x".repeat(70000)];
const files:Record<string,string>={};
const walk=(directory:string):void=>{for(const entry of readdirSync(directory,{withFileTypes:true})){const path=join(directory,entry.name);if(entry.isDirectory())walk(path);else files[relative(store,path)]=readFileSync(path).toString("hex");}};

const stored:{content:string;sha256:string;bytes:number}[]=[];
for(const [index,content] of contents.entries()){
 const source=join(work,`source-${index}`);writeFileSync(source,content);
 const result=await storeBlobV1(store,origin,source);
 stored.push({content:Buffer.from(content).toString("hex"),sha256:result.sha256,bytes:result.bytes});
}
const again=join(work,"again");writeFileSync(again,"hello");
const second=await storeBlobV1(store,origin,again);

const hlc=(ms:number,counter=0,name=origin):string=>formatHlcV1({ms,counter},name);
const day=86_400_000,now=1_790_000_000_000,sha="a".repeat(64);
const entries:Record<string,FleetManifestEntryV1>={
 "a.txt":{hlc:hlc(now-day),operation:"put",sha256:sha,bytes:3,executable:false},
 "dir/ü \"q\".txt":{hlc:hlc(now-2*day,1),operation:"put",sha256:"b".repeat(64),bytes:10,executable:true},
 "link":{hlc:hlc(now-day,2),operation:"link",target:"dir/a.txt"},
 "fresh-delete":{hlc:hlc(now-5*day),operation:"delete"},
 "old-delete":{hlc:hlc(now-100*day),operation:"delete"}
};
const manifest=new Map(Object.entries(entries));
const snapshotHlc=hlc(now,0);
const file=await writeSnapshotV1(store,origin,snapshotHlc,manifest,{beta:{segment:2,bytes:30},alpha:{segment:1,bytes:7}});
const older=hlc(now-day,9);
await writeSnapshotV1(store,origin,older,new Map([["only.txt",entries["a.txt"]!]]),{});
mkdirSync(join(store,"v1","snapshots","broken"),{recursive:true});
writeFileSync(join(store,"v1","snapshots","broken",`${hlc(now+day,0,"broken")}.json`),"{not json");
const newest=await readNewestSnapshotV1(store);

walk(store);
const snapshotName=relative(store,file);

const documents=[
 `{"version":1,"hlc":"x","manifest":{"a":{"hlc":"1"},"b":[1,{"c":"}"}]},"cursors":{}}`,
 ` {\n "manifest" : { } , "other" : "te\\"xt}" , "list":[ {"k":1} , 2 ] }\n`,
 `{"manifest":{"é ✓":{"n":1}},"tail":null}`,
 `{}`,
 `{"manifest":{"a":1`,
 `[]`,
 `{"manifest":{"a":1} x}`
];
const streams:{document:string;chunk:number;trace:unknown[];opened:string[];failed:boolean}[]=[];
const dir=join(work,"streams");mkdirSync(dir);
for(const [index,document] of documents.entries())for(const chunk of [1,3,16384]){
 const path=join(dir,`d${index}`);writeFileSync(path,document);
 const trace:unknown[]=[],opened:string[]=[];let failed=false;
 try{await streamMembersV1(path,new Set(["manifest"]),(outer,inner,text)=>{trace.push([outer,inner??null,text]);},outer=>{opened.push(outer);},chunk);}catch{failed=true;}
 streams.push({document,chunk,trace,opened,failed});
}

const staging=join(store,"v1","tmp");mkdirSync(staging,{recursive:true});
const names=[`${origin}-99999999-1-0123456789abcdef`,`${origin}-42-0123456789abcdef`,`beta-99999999-1-0123456789abcdef`,`${origin}-99999999-1-0123456789abcdeg`,".nfs0001",`old-file`,`young-file`];
const clock=1_790_000_000;
for(const name of names)writeFileSync(join(staging,name),name==="old-file"?"1234567":"1");
const reclaimNow=clock*1000+1000;
const reclaimed={own:await reclaimStagingV1(store,{originId:origin,now:reclaimNow})};
const left=readdirSync(staging).sort();
const reclaimedOld=await reclaimStagingV1(store,{olderThanMilliseconds:3600_000,now:Date.now()+7_200_000});
const leftAfterOld=readdirSync(staging).sort();

const horizon=[
 {entry:entries["old-delete"]!,snapshot:snapshotHlc,expired:expiredTombstoneV1(entries["old-delete"]!,snapshotHlc)},
 {entry:entries["fresh-delete"]!,snapshot:snapshotHlc,expired:expiredTombstoneV1(entries["fresh-delete"]!,snapshotHlc)},
 {entry:entries["a.txt"]!,snapshot:snapshotHlc,expired:expiredTombstoneV1(entries["a.txt"]!,snapshotHlc)}
];
const horizons=[[hlc(now-100*day),snapshotHlc],[hlc(now-89*day),snapshotHlc],[hlc(now-90*day-1),snapshotHlc]].map(([entry,snapshot])=>({entry,snapshot,expired:expiredHorizonV1(entry!,snapshot!)}));

const out={origin,stored,secondCreated:second.created,blobs:Object.fromEntries(Object.entries(files).filter(([name])=>name.includes("blobs"))),snapshot:{name:snapshotName,hlc:snapshotHlc,text:readFileSync(file,"utf8"),manifest:entries,cursors:{beta:{segment:2,bytes:30},alpha:{segment:1,bytes:7}},older,newest:{hlc:newest?.hlc,size:newest?.manifest.size,cursors:newest?.cursors}},streams,staging:{names,now:reclaimNow,own:reclaimed.own,left,olderThanMilliseconds:3600_000,aheadMilliseconds:7_200_000,old:reclaimedOld,leftAfterOld},horizon,horizons};
rmSync(work,{recursive:true,force:true});
writeFileSync(process.argv[2]!,JSON.stringify(out,null,1)+"\n");
