const ts=require("typescript");
const files=["✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧬️schema/🟦️.ts", "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🧬️schema/🟦️.ts"];
const program=ts.createProgram(files,{strict:true,noEmit:true,skipLibCheck:true,target:ts.ScriptTarget.ES2022,types:[]});
const errors=ts.getPreEmitDiagnostics(program);
for(const error of errors)console.error(error.file?.fileName,error.start,ts.flattenDiagnosticMessageText(error.messageText," "));
if(errors.length)process.exitCode=1;else console.log("Lowpoly schema types passed");
