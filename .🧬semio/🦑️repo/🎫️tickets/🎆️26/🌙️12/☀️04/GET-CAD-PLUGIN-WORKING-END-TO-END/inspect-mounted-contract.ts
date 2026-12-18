import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";
const root="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/";
const [file,...names]=process.argv.slice(2);
if(file==="--search"){const walk=(dir:string)=>{for(const entry of readdirSync(dir,{withFileTypes:true})){const path=join(dir,entry.name);if(entry.isDirectory())walk(path);else if(entry.isFile()&&path.endsWith(".ts")){const text=readFileSync(path,"utf8");if(names.some(x=>text.includes(x)))console.log(path);}}};walk(root);process.exit(0);}
const text=readFileSync(root+file,"utf8"), tree=ts.createSourceFile(file,text,ts.ScriptTarget.Latest,true);
for(const node of tree.statements){const name=(node as ts.NamedDeclaration).name?.getText(tree);if(name&&names.includes(name))console.log(node.getText(tree));if(names[0]==="--find"&&names.slice(1).some(x=>node.getText(tree).includes(x)))console.log(`${name??ts.SyntaxKind[node.kind]}:${tree.getLineAndCharacterOfPosition(node.getStart(tree)).line+1}: ${node.getText(tree).slice(0,350)}`);if(names[0]==="--full"&&names.slice(1).some(x=>node.getText(tree).includes(x)))console.log(node.getText(tree));}
