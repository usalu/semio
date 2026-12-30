import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import ts from "typescript";
import {posix} from "node:path";
const root="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity",p=`${root}/📏️decision/🟦️.ts`,data=await readFile(p,"utf8"),tree=ts.createSourceFile(p,data,ts.ScriptTarget.Latest,true),defs=tree.statements.filter((n):n is ts.FunctionDeclaration=>ts.isFunctionDeclaration(n)&&n.name?.text==="describeHostHolderCommandV1");
console.log(JSON.stringify({sha256:createHash("sha256").update(data).digest("hex"),count:defs.length}));for(const d of defs)console.log(JSON.stringify({line:tree.getLineAndCharacterOfPosition(d.getStart(tree)).line+1,text:d.getText(tree)}));
for(const name of ["🧫️fixtures/🔣️.json","🐍️oracle/🐍️.py"]){const text=await readFile(`${root}/🧪️tests/🪤️foreign-row/${name}`,"utf8");console.log(JSON.stringify({name,sha256:createHash("sha256").update(text).digest("hex"),text}));}
const fixture=JSON.parse(await readFile(`${root}/🧪️tests/🪤️foreign-row/🧫️fixtures/🔣️.json`,"utf8"));for(const d of defs){const code=ts.transpileModule(d.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;const fn=Function("posix",`${code};return describeHostHolderCommandV1;`)(posix);const failures=fixture.commands.flatMap((row:any)=>fn(row.command,row.repository??fixture.repository,row.home??fixture.home)===row.shown?[]:[row.name]);console.log(JSON.stringify({line:tree.getLineAndCharacterOfPosition(d.getStart(tree)).line+1,cases:fixture.commands.length,failures}));}
