import ts from "typescript";
import {readFileSync,writeFileSync,existsSync} from "node:fs";
import {dirname,resolve,relative} from "node:path";
const root=process.cwd(),entry=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🟦️.ts"),prior=readFileSync(resolve(root,".cache/f/preserved-held/af33fa71cad0cfe2bc8c03252adc90edfed569069088ef33e1bacfe4b4699cd9/payload"),"utf8");
const opts:ts.CompilerOptions={moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,resolveJsonModule:true,allowJs:true};
const info=JSON.parse(readFileSync(resolve(import.meta.dir,"🗑️generated/build-mode-extraction.json"),"utf8")) as {new:string;payload:string}; const candidate=resolve(root,info.new),candidateBody=readFileSync(resolve(root,".cache/f/preserved-held",info.payload,"payload"),"utf8");
function scan(older:boolean, proposed=false){
 const queue:[[string,string[]]]|[string,string[]][]=[[entry,[entry]]],seen=new Set<string>(),hub:string[][]=[],start=Date.now();let incomplete=false;
 while(queue.length){
  if(seen.size>=2500||Date.now()-start>30000){incomplete=true;break;}
  const [file,chain]=queue.shift()!;if(seen.has(file))continue;seen.add(file);
  if(relative(root,file).startsWith("🌎️hub/")){hub.push(chain.map(path=>relative(root,path)));if(hub.length>=5)break;}
  if(!/\.(?:ts|mts|js|mjs)$/u.test(file))continue;
  let body:string;try{body=file===candidate?candidateBody:older&&file===entry?prior:readFileSync(file,"utf8");if(proposed&&file===entry)body=body.replace("../../🧭️invocation/🟦️.ts","../../🎚️mode/🧭️selection/🟦️.ts");}catch{continue;}
  const ast=ts.createSourceFile(file,body,ts.ScriptTarget.Latest,true),imports:string[]=[];
  function visit(node:ts.Node){
   if(ts.isImportDeclaration(node)&&!node.importClause?.isTypeOnly&&ts.isStringLiteral(node.moduleSpecifier))imports.push(node.moduleSpecifier.text);
   else if(ts.isExportDeclaration(node)&&!node.isTypeOnly&&node.moduleSpecifier&&ts.isStringLiteral(node.moduleSpecifier))imports.push(node.moduleSpecifier.text);
   else if(ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword&&node.arguments.length===1&&ts.isStringLiteral(node.arguments[0]!))imports.push(node.arguments[0]!.text);
   ts.forEachChild(node,visit);
  }visit(ast);
  for(const name of imports){if(!name.startsWith("."))continue;const manual=resolve(dirname(file),name),found=proposed&&manual===candidate?candidate:ts.resolveModuleName(name,file,opts,ts.sys).resolvedModule?.resolvedFileName;if(found&&(found===candidate||existsSync(found))&&!found.includes("/node_modules/"))queue.push([resolve(found),[...chain,resolve(found)]]);}
 }
 return {visited:seen.size,incomplete,hub};
}
const old=scan(true),current=scan(false),proposed=scan(false,true),out={old,current,proposed};writeFileSync(resolve(import.meta.dir,"snapshot-import-extraction-audit.md"),"# Snapshot Import Audit\n\nRead-only bounded static literal import graph; dynamic computed imports and non-import resource reads are not covered. The prior version is read from the verified recovery payload.\n\n"+JSON.stringify(out,null,2)+"\n");console.log(JSON.stringify({old:{visited:old.visited,incomplete:old.incomplete,hub:old.hub.length},current:{visited:current.visited,incomplete:current.incomplete,hub:current.hub.length},proposed:{visited:proposed.visited,incomplete:proposed.incomplete,hub:proposed.hub.length}}));
