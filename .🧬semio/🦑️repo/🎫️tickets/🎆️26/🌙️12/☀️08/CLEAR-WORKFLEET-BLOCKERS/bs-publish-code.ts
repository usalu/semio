import {readFile} from "node:fs/promises";
import {join} from "node:path";
const {publishCodeSnapshotV1,verifyCodeSnapshotV1,codeDirectoryV1}=await import(`${process.argv[2]}/files/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🟦️.ts`);

const root="/Users/ueli/Documents/semio",store="/Users/Shared/semio-store";
const attest=JSON.parse(await readFile(join(store,"v1","origins","g1-server","attest.json"),"utf8")) as {daemonDigest:string};
const digest=attest.daemonDigest;
const broken=await verifyCodeSnapshotV1(join(codeDirectoryV1(root),digest));
console.log("digest",digest,"local seal",broken??"intact");
if(broken!==null)process.exit(1);
console.log(JSON.stringify(await publishCodeSnapshotV1({root,store,digest,originId:"g1-server"},{beat:()=>{}})));
