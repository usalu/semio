import {resolve} from "node:path";
const [input,path,output] = Bun.argv.slice(2);
const overlay = new Map(Object.entries(await Bun.file(path).json()));
const built = await Bun.build({entrypoints:[input],target:"bun",external:["bun:test"],tsconfig:resolve("tsconfig.json"),plugins:[{name:"exact source overlay",setup(build){build.onLoad({filter:/\.[cm]?[jt]sx?$|\.json$/},({path})=>{const contents=overlay.get(resolve(path));if(contents===undefined)return;return {contents,loader:path.endsWith(".json")?"json":"ts"};});}}]});
if(!built.success||built.outputs.length!==1)throw new AggregateError(built.logs,"Test bundle failed");
await Bun.write(output,built.outputs[0]);