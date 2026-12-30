import ts from "typescript";
import {readFileSync,writeFileSync,existsSync} from "node:fs";
import {dirname,resolve,relative} from "node:path";
const root=process.cwd(),entry=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🟦️.ts"),prior=readFileSync(resolve(root,".cache/f/preserved-held/af33fa71cad0cfe2bc8c03252adc90edfed569069088ef33e1bacfe4b4699cd9/payload"),"utf8");
const opts:ts.CompilerOptions={moduleResolution:ts.ModuleResolutionKind.Bundler,allowImportingTsExtensions:true,resolveJsonModule:true,allowJs:true};
function scan(older:boolean){
 const queue:[[string,string[]]]|[string,string[]][]=[[entry,[entry]]],seen=new Set<string>(),hub:string[][]=[],start=Date.now();let incomplete=false;
 while(queue.length){
  if(seen.size>=2500||Date.now()-start>30000){incomplete=true;break;}
  const [file,chain]=queue.shift()!;if(seen.has(file))continue;seen.add(file);
  if(relative(root,file).startsWith("🌎️hub/")){hub.push(chain.map(path=>relative(root,path)));if(hub.length>=5)break;}
  if(!/\.(?:ts|mts|js|mjs)$/u.test(file))continue;
  let body:string;try{body=older&&file===entry?prior:readFileSync(file,"utf8");}catch{continue;}
  const ast=ts.createSourceFile(file,body,ts.ScriptTarget.Latest,true),imports:string[]=[];
  function visit(node:ts.Node){
   if(ts.isImportDeclaration(node)&&!node.importClause?.isTypeOnly&&ts.isStringLiteral(node.moduleSpecifier))imports.push(node.moduleSpecifier.text);
   else if(ts.isExportDeclaration(node)&&!node.isTypeOnly&&node.moduleSpecifier&&ts.isStringLiteral(node.moduleSpecifier))imports.push(node.moduleSpecifier.text);
   else if(ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword&&node.arguments.length===1&&ts.isStringLiteral(node.arguments[0]!))imports.push(node.arguments[0]!.text);
   ts.forEachChild(node,visit);
  }visit(ast);
  for(const name of imports){if(!name.startsWith("."))continue;const found=ts.resolveModuleName(name,file,opts,ts.sys).resolvedModule?.resolvedFileName;if(found&&existsSync(found)&&!found.includes("/node_modules/"))queue.push([resolve(found),[...chain,resolve(found)]]);}
 }
 return {visited:seen.size,incomplete,hub};
}
const old=scan(true),current=scan(false),out={old,current};writeFileSync(resolve(import.meta.dir,"snapshot-import-audit.md"),"# Snapshot Import Audit\n\nRead-only bounded static literal import graph; dynamic computed imports and non-import resource reads are not covered. The prior version is read from the verified recovery payload.\n\n"+JSON.stringify(out,null,2)+"\n");console.log(JSON.stringify({old:{visited:old.visited,incomplete:old.incomplete,hub:old.hub.length},current:{visited:current.visited,incomplete:current.incomplete,hub:current.hub.length}}));
