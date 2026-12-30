/** 🪛️ lane-mount.ts <lane>: mounts the image of one born, idle compiler lane again with the repository's own `ensureLaneImageV1`, under the lane claim. Run from the repository root. */
import{join,resolve}from"node:path";

const id=process.argv[2];
if(!id)throw Error("usage: lane-mount.ts <lane>");
const root=join(resolve(process.cwd(),".cache"),"b","r","m","u"),base=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache";
const{ensureLaneImageV1,laneImagePortsV1}=await import(base+"/🧵️lane/🏊️pool/🧩️image/🟦️.ts"),{tryClaimV1}=await import(base+"/🔒️lock/🟦️.ts");
const claim=tryClaimV1(join(root,"locks"),"lane-"+id);
if(claim===undefined)throw Error("the lane claim is taken");
try{console.log(JSON.stringify(await ensureLaneImageV1(root,id,await laneImagePortsV1(root))));}
finally{claim.release();}
process.exit();
