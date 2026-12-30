const[root,config]=process.argv.slice(2),j='/Users/ueli/Documents/semio/.cache/b/d/m/j/a9e7944cae8497be6107/node_modules',ts=require(j+'/typescript');
const cfg=JSON.parse(require('fs').readFileSync(config,'utf8'));
const parsed=ts.parseJsonConfigFileContent(cfg,ts.sys,root);
const program=ts.createProgram(parsed.fileNames,parsed.options);
console.log('program',program.getSourceFiles().length,'files');
let done=0;
for(const file of parsed.fileNames){
  const source=program.getSourceFile(file);
  for(const d of [...program.getSyntacticDiagnostics(source),...program.getSemanticDiagnostics(source)]){
    const at=d.file?d.file.getLineAndCharacterOfPosition(d.start):undefined;
    console.log('D',file.slice(file.indexOf('🏗️build/')),at?at.line+1:0,'TS'+d.code,ts.flattenDiagnosticMessageText(d.messageText,' ').slice(0,200));
  }
  done++;
}
console.log('checked',done);
