import {mkdir,rm,symlink,lstat} from "node:fs/promises";
import {join,dirname,isAbsolute,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {readFileSync} from "node:fs";
import {DatabaseSync} from "node:sqlite";
import assert from "node:assert/strict";
import Ajv from "ajv";
import ts from "typescript";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/";
const cases=JSON.parse(readFileSync(base+"🧪️tests/🧊️directories.json","utf8")),valid=new Ajv({strict:false}).compile({type:"array",items:{type:"object",required:["name","paths","allowed"],properties:{name:{type:"string"},paths:{type:"array",items:{type:"string"}},allowed:{type:"boolean"}}}});
assert.equal(valid(cases),true);
const tree=ts.createSourceFile("memo.ts",readFileSync(base+"🧊️memo/🟦️.ts","utf8"),ts.ScriptTarget.Latest,true),names=["nxAuthorizerMemoPathSafeV1","nxAuthorizerMemoDirectoryPathsV1","nxAuthorizerMemoDirectoriesV1"],nodes=tree.statements.filter(n=>ts.isFunctionDeclaration(n)&&names.includes(n.name?.text));
assert.equal(nodes.length,3);
const code=ts.transpileModule(nodes.map(n=>n.getText(tree).replace(/^export /u,"")).join("\n")+";return nxAuthorizerMemoDirectoriesV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,run=new Function("dirname","isAbsolute","join","lstat","Buffer",code)(dirname,isAbsolute,join,lstat,Buffer);
const root=fileURLToPath(new URL("./🗑️generated/authorizer-directories/",import.meta.url));await rm(root,{recursive:true,force:true});await mkdir(join(root,"a","b"),{recursive:true});try{await symlink("a",join(root,"link"),"dir");}catch{}
const db=new DatabaseSync(":memory:"),match=db.prepare("select ?1 = ?2 as matches");
for(const row of cases){const result=await run(root,row.paths);assert.equal(Number(match.get(Number(result!==undefined),Number(row.allowed)).matches),1,row.name);}
db.close();console.log("directory capture agrees with SQLite on "+cases.length+" cases");
