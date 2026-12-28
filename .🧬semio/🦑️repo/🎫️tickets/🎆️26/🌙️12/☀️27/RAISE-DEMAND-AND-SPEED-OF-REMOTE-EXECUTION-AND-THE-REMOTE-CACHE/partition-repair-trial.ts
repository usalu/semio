/** 🧪️ Tries the repair of a cache partition whose anchor was emptied and whose receipt is missing: births one below a scratch folder, fills and damages it like `.cache/b/p`, writes both files again from what is there and asks the product's own checks. Usage: bun partition-repair-trial.ts <scratch folder> */
import {lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const scratch=process.argv[2];if(!scratch?.startsWith("/private/tmp/claude-501/"))throw Error("scratch folder required");
const base="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/",directory=await import(base+"📁️directory/🟦️.ts"),birth=await import(base+"🧱️fixed/🌱️birth/🟦️.ts");
const budget=(await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts")).repositoryCacheBudgetV1("/Users/ueli/Documents/semio").partitions.products;
const at=join(scratch,"p"),anchor=join(at,"fixed.dir"),receipt=join(at,"image.json"),state=()=>{try{return directory.observeNativeDirectoryStateV1(at);}catch(error){return "refused: "+(error as Error).message;}},verdict=()=>birth.nativeFixedPartitionVerdictV1(at,anchor,receipt,join(at,"m")),envelope=()=>{try{birth.requireNativeFixedUnpublishedEnvelopeV1(at,["fixed.dir","v","m"],true);return "would be emptied";}catch{return "stays in place";}};
mkdirSync(join(at,"m"),{recursive:true});directory.allocateNativeDirectoryV1({directory:at,filesystemBytes:budget.filesystemBytes,maximumPhysicalBytes:budget.capacityBytes});directory.activateNativeDirectoryV1(at);
const original=readFileSync(anchor,"utf8");writeFileSync(join(at,"m","index"),"in use");mkdirSync(join(at,"usage"));console.log("healthy:",state());
writeFileSync(anchor,"");console.log("damaged:",state(),"|",verdict(),"|",envelope());
const placeholder=directory.observeNativeDirectoryIdentityV1(join(at,"v"));if(readdirSync(join(at,"v")).length)throw Error("the placeholder is not empty");
const bytes=directory.nativeDirectoryAnchorBytesV1({filesystemBytes:budget.filesystemBytes,maximumPhysicalBytes:budget.capacityBytes,underlying:placeholder,...JSON.parse(original).caseFold?{caseFold:JSON.parse(original).caseFold}:{}});
writeFileSync(anchor+".new",bytes,{mode:0o600,flag:"wx"});renameSync(anchor+".new",anchor);
console.log("anchor again:",state(),"| same as the original:",readFileSync(anchor,"utf8")===original,"|",verdict());
const file=lstatSync(anchor);writeFileSync(receipt+".new",JSON.stringify({version:1,mountDirectory:placeholder,platform:process.platform,dev:file.dev,ino:file.ino,size:file.size,filesystemBytes:budget.filesystemBytes,maximumPhysicalBytes:budget.capacityBytes}),{mode:0o600,flag:"wx"});renameSync(receipt+".new",receipt);
console.log("receipt:",readFileSync(receipt,"utf8"));console.log("content untouched:",readFileSync(join(at,"m","index"),"utf8"),"| budget",budget.filesystemBytes,budget.capacityBytes);
