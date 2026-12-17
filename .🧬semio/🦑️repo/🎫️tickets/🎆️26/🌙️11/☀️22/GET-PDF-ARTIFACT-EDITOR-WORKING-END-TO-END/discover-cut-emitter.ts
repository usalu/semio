import {createHash} from "node:crypto";
import {readFileSync,readdirSync} from "node:fs";
import {join,resolve} from "node:path";

const [productsRoot,sourceRoot]=process.argv.slice(2);
if(!productsRoot||!sourceRoot)throw Error("Expected products root and exact retained source root");
const root=resolve(productsRoot),source=resolve(sourceRoot),platform=process.platform,base=join(root,"ep",platform),sha=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex"),found=[];
for(const name of readdirSync(base)){
 if(!/^[a-f0-9]{64}$/u.test(name))continue;
 const directory=join(base,name);
 try{
  const binary=readFileSync(join(directory,platform==="win32"?"semio-plugin-describe.exe":"semio-plugin-describe")),receipt=readFileSync(join(directory,"compilation","receipt.json")),indexBytes=readFileSync(join(directory,"compilation","index.json")),index=JSON.parse(indexBytes.toString()),origin=index.origin,pin=[sha(binary),sha(receipt),sha(indexBytes)];
  if(origin?.workspace!==source||origin?.cwd!==source||origin?.manifest!==join(source,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml")||origin?.mode!=="prototype"||index.receipt?.sha256!==pin[1])continue;
  if(sha(JSON.stringify([1,"prototype",platform,...pin]))!==name)continue;
  found.push({directory,sourceRoot:source,pin:pin.join(":"),origin});
 }catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
}
if(!found.length)throw Error("No complete exact-source emitter publication found");
console.log(JSON.stringify(found,null,2));
