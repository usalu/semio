import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";

const root=process.cwd(),processRoot="🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript",closure="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure",entry="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🧰️tool-check/🔌️builder/🟦️.ts";
const routing=await import(join(root,processRoot,"🧭️routing/🟦️.ts")),execution=await import(join(root,processRoot,"🎛️execution/🟦️.ts")),compiler=await import(join(root,closure,"🏗️compiler/🟦️.ts")),source=await import(join(root,closure,"🟦️.ts")),contents=await import(join(root,closure,"🧪️tests/🗃️contents/🟦️.ts")),launch=await import(join(root,closure,"🍞️bun/🚚️launch/🟨️.mjs"));
const stage=join(import.meta.dirname,"🗑️generated/nl/tree",entry),staged=readFileSync(stage,"utf8"),live=readFileSync(join(root,entry),"utf8");
const mode=process.argv[2]??"new",base=mode==="old"?live:staged,bytes=Buffer.from(base+`\nexport async function runCapturedBuildSourceV1(args){const ports=await toolBuilderPortsV1(args[0]??process.cwd(),{read:()=>undefined},toolLastGoodV1([]),"en");if(ports.stars("example.ts",'export * from "./fixture";').length!==1)throw Error("compiler port failed");console.log("owner compiler passed");}\n`),sha=createHash("sha256").update(bytes).digest("hex");
await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:nl-sealed",maximumElapsedMilliseconds:120000},{},Date.now()),async original=>{
 const control=routing.createIssuedResourceControlV1(original,"test:nl-sealed",0),snapshot=await compiler.captureCompilerBuildSourceClosureV1(root,entry,original,control),files=snapshot.files.map((row:any)=>row.path===entry?{...row,sha256:sha,size:bytes.length}:row),shown=contents.derivedV1(snapshot,files,new Map([[sha,bytes]])),publication=source.buildSourceClosureTextV1(shown);
 console.log("entry",entry,"compiler",files.find((row:any)=>row.path===entry)?.imports?.typescript,"mode",mode);
 await execution.runOwnedCommand(process.execPath,launch.capturedLoaderArgumentsV1(source.buildSourceClosureStreamLoaderV1,[publication.sha256,...process.argv[3]?[process.argv[3]]:[]]),root,"test:nl-sealed",100000,{control,signal:control.signal,env:{...routing.scriptResourceProcessEnvironmentV1(control,process.env),...contents.publishedV1(shown)},auxiliaryInput:{version:1,text:publication.text}});
});
