import ts from "typescript"
import {resolve} from "node:path"
const entries=process.argv.slice(2).map(p=>resolve(p))
const options={module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,strict:true,allowImportingTsExtensions:true,target:ts.ScriptTarget.ESNext,jsx:ts.JsxEmit.ReactJSX,types:["node","bun"],resolveJsonModule:true,skipLibCheck:true,noEmit:true}
const host=ts.createCompilerHost(options)
const read=host.getSourceFile.bind(host)
host.getSourceFile=(name,...args)=>entries.includes(resolve(name))||name.includes("/🗓️schedule/")||name.includes("/🎫️session/")||name.includes("/🔗️AgentBridge/")||name.includes("node_modules")||name.endsWith(".json")?read(name,...args):undefined
const program=ts.createProgram(entries,options,host)
for(const name of entries){
 const source=program.getSourceFile(name)
 for(const diag of [...program.getSyntacticDiagnostics(source),...program.getSemanticDiagnostics(source)]){
  if([2307,7006,7031,7016].includes(diag.code))continue
  console.log(entries.indexOf(name),source.getLineAndCharacterOfPosition(diag.start).line+1,diag.code,ts.flattenDiagnosticMessageText(diag.messageText," "))
 }
}
