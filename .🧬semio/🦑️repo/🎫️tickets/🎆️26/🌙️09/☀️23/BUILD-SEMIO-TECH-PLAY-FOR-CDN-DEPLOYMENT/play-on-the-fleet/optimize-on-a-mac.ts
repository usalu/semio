/** 🪶️ Runs play's own `wasm-opt` step over the core module of one component on an idle machine of the fleet, never on this one: a refusal is printed with its reason and nothing is run here. Prints sizes raw and after gzip, minutes and the machine.
 * Usage, from the checkout root: bun optimize-on-a-mac.ts <component.wasm> <output folder> [--peak=<MB>] [--seconds=<n>] [--plan: only say what would be sent]
 * @see https://github.com/WebAssembly/component-model/blob/main/design/mvp/Binary.md */
import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,statSync,writeFileSync} from "node:fs";
import {basename,join,resolve} from "node:path";
import {gzipSync} from "node:zlib";

const root=process.cwd(),build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),materialization=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization");
const {offloadCommandV1,offloadModeV1}=await import(join(build,"🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts")),{pluginWasmOptToolV1}=await import(join(materialization,"🪶️wasm-opt/🟦️.ts"));
const plain=process.argv.slice(2).filter(word=>!word.startsWith("--")),option=(name:string)=>process.argv.find(word=>word.startsWith(`--${name}=`))?.slice(name.length+3);
const [source,folder]=[resolve(plain[0]!),resolve(plain[1]!)],bytes=readFileSync(source),mb=(value:number)=>(value/1e6).toFixed(1)+" MB",sizes=(data:Uint8Array)=>`${mb(data.byteLength)}, gzip ${mb(gzipSync(data,{level:9}).byteLength)}`;

function number(at:number):[number,number]{let value=0,scale=1;for(;;){const byte=bytes[at++]!;value+=(byte&127)*scale;if(byte<128)return [value,at];scale*=128;}}
function coreModules():Uint8Array[]{
 if(bytes[6]===0)return [bytes];
 const found:Uint8Array[]=[];
 for(let at=8;at<bytes.length;){const kind=bytes[at]!,[size,body]=number(at+1);if(kind===1)found.push(bytes.subarray(body,body+size));at=body+size;}
 return found;
}

mkdirSync(folder,{recursive:true});
const cores=coreModules().sort((left,right)=>right.length-left.length),core=cores[0]!,input=join(folder,basename(source,".wasm")+".core.wasm"),output=input.replace(".core.wasm",".optimized.wasm");
writeFileSync(input,core);
const tool=pluginWasmOptToolV1({repoRoot:root},core.length),digest=createHash("sha256").update(readFileSync(tool.command)).digest("hex"),peakMegabytes=Number(option("peak")??4096),seconds=Number(option("seconds")??1800);
console.log(`${basename(source)}: ${cores.length} core modules, the largest ${sizes(core)}`);
console.log(`wasm-opt ${digest.slice(0,12)} ${tool.args.join(" ")} | ${peakMegabytes} MB, ${seconds} s, offload ${offloadModeV1(process.env)}`);
if(process.argv.includes("--plan"))process.exit(0);
const outcome=await offloadCommandV1({tool:{name:"wasm-opt",digest},arguments:["@root/in/core.wasm",...tool.args,"-o","@root/out/core.wasm"],inputs:new Map([["in/core.wasm",input]]),outputs:new Map([["out/core.wasm",output]]),peakMegabytes,seconds,predictedMilliseconds:seconds*1000,ports:{uploadMilliseconds:900_000},root:folder,environment:{...process.env,SEMIO_WORKSPACE_ROOT:root},label:`wasm-opt ${basename(input)}`,key:null,onStage:(stage:unknown)=>console.log(new Date().toLocaleTimeString("de-CH"),JSON.stringify(stage))});
console.log(JSON.stringify({...outcome,stdout:undefined,stderr:String((outcome as {stderr?:unknown}).stderr??"").slice(0,400)}));
if(outcome.kind!=="done")process.exit(3);
console.log(`optimized: ${sizes(readFileSync(output))}, ${statSync(output).size} bytes`);
