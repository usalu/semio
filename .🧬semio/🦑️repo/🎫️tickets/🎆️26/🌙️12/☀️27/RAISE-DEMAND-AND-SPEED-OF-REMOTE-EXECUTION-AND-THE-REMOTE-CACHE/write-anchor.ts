/** ⚓️ Writes the anchor of a directory partition whose content lies in `m` beside an empty placeholder `v`, with the product's own functions from a rebuilt promoted command. Moves nothing. Refuses when anything differs from what is expected. Without `--write` it only checks. Usage: bun run write-anchor.ts <tree> <partition directory> <expected inode of v> <filesystem bytes> <maximum physical bytes> [--write] */
import {closeSync,existsSync,fsyncSync,lstatSync,openSync,readFileSync,readdirSync,renameSync,rmSync,writeSync} from "node:fs";
import {basename,join} from "node:path";
const [tree,directory,inode,filesystem,maximum,write]=process.argv.slice(2) as [string,string,string,string,string,string?],storage=join(tree,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage");
const {nativeDirectoryAnchorBytesV1,observeNativeDirectoryStateV1,readNativeDirectoryAnchorFileV1}=await import(join(storage,"📁️directory/🟦️.ts")),{nativeFixedPartitionVerdictV1}=await import(join(storage,"🧱️fixed/🌱️birth/🟦️.ts"));
const refuse=(reason:string):never=>{console.log("refused: "+reason);process.exit(1);},stamp=(path:string)=>{const row=lstatSync(path,{bigint:true});return{dev:String(row.dev),ino:String(row.ino),mode:Number(row.mode)};},anchor=join(directory,"fixed.dir"),content=join(directory,"m"),empty=join(directory,"v"),receipt=join(directory,"image.json");
if(basename(directory)!=="p")refuse("only the products partition is exempt from the sweep of the mesh program while it has no receipt");
if(existsSync(receipt)||existsSync(join(directory,"fixed.dmg")))refuse("a receipt or an image is there");
if(!lstatSync(empty).isDirectory()||readdirSync(empty).length>0||stamp(empty).ino!==inode)refuse("v is not the empty folder expected");
if(!lstatSync(content).isDirectory()||stamp(content).dev!==stamp(directory).dev||readdirSync(content).length===0)refuse("m holds no content on the same device");
if(existsSync(anchor)&&lstatSync(anchor).size>0)refuse("an anchor with content is there");
const before=stamp(content),names=readdirSync(content).sort().join(),bytes:Buffer=nativeDirectoryAnchorBytesV1({version:1,kind:"directory-partition",filesystemBytes:Number(filesystem),maximumPhysicalBytes:Number(maximum),underlying:stamp(empty),caseFold:"insensitive"});
console.log("anchor to write: "+bytes.toString().trim());
if(write!=="--write"){console.log("checked only, nothing written");process.exit(0);}
const temporary=anchor+".new",file=openSync(temporary,"wx",0o600);
try{writeSync(file,bytes);fsyncSync(file);}finally{closeSync(file);}
try{renameSync(temporary,anchor);}catch(error){rmSync(temporary,{force:true});throw error;}
readNativeDirectoryAnchorFileV1(directory);
console.log(JSON.stringify({verdict:nativeFixedPartitionVerdictV1(directory,anchor,receipt,content),state:observeNativeDirectoryStateV1(directory),contentUnchanged:JSON.stringify(stamp(content))===JSON.stringify(before)&&readdirSync(content).sort().join()===names,bytesAsWritten:readFileSync(anchor).equals(bytes)}));
