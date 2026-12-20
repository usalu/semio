const ts=require("typescript");
const files=process.argv.slice(2);
const program=ts.createProgram(files,{strict:true,allowImportingTsExtensions:true,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,resolveJsonModule:true,skipLibCheck:true,noEmit:true,target:ts.ScriptTarget.ESNext,types:["node","bun"]});
for(const f of files){
 const source=program.getSourceFile(f);
 if(!source)throw Error(f);
 const diagnostics=[...program.getSyntacticDiagnostics(source),...program.getSemanticDiagnostics(source)];
 for(const d of diagnostics) console.error(f.split("/").at(-1),source.getLineAndCharacterOfPosition(d.start).line+1,ts.flattenDiagnosticMessageText(d.messageText," "));
 if(diagnostics.length)process.exitCode=1;
}
