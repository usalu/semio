import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/native-shape.ts");
export const preimage="9bf577503d240589bbd4ee1ac30461eaf04994b0e98dac5cb183f8ae3c850749";
function replace(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("shape leaf anchor "+a);return s.replace(a,b)}
export function shapeLeaf(s:string){
s=replace(s,'interface Job {value:unknown;schema:Shape;document:Shape;depth:number}','interface Job {value:unknown;schema:Shape;document:Shape;depth:number}\nconst signedLimit=1n<<63n,unsignedLimit=1n<<64n;');
s=replace(s,'if(document===documents.snapshot&&["/$defs/EntityId","/$defs/Unsigned64","/$defs/Signed64"].includes(pointer??"")){nativeInteger=pointer!.split("/").at(-1);break;}','if(document===documents.snapshot&&(pointer==="/$defs/EntityId"||pointer==="/$defs/Unsigned64"||pointer==="/$defs/Signed64")){nativeInteger=pointer==="/$defs/EntityId"?"EntityId":pointer==="/$defs/Unsigned64"?"Unsigned64":"Signed64";break;}');
s=replace(s,'value<-(1n<<63n)||value>=(1n<<63n):value<(nativeInteger==="EntityId"?1n:0n)||value>=(1n<<64n)','value< -signedLimit||value>=signedLimit:value<(nativeInteger==="EntityId"?1n:0n)||value>=unsignedLimit');
return s;
}
export function register(){const input=readFileSync(sourceFile,"utf8");if(createHash("sha256").update(input).digest("hex")!==preimage)throw Error("native shape preimage changed");const contents=shapeLeaf(input);plugin({name:"shape-leaf",setup(build){const filter=new RegExp("^"+sourceFile.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(sourceFile)}));}})}
