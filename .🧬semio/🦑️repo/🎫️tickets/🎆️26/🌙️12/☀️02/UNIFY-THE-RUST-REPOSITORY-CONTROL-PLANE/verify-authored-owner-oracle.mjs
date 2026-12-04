/** 🔬️ Compares native authored owner facts and exit status with independent TypeScript and Ajv. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {spawnSync} from "node:child_process";

const [worker, source, dependencies] = process.argv.slice(2);
const require = createRequire(resolve(dependencies, "package.json"));
const ts = require("typescript");
const Ajv = require("ajv");
const read = name => JSON.parse(readFileSync(resolve(source, name)));
const schema = read("🔣️.json");
const fixture = read("cases.json");
const ajv = new Ajv({strict: false});
const requestRule = ajv.compile(schema);
const responseRule = ajv.compile({...schema,$ref:"#/definitions/Result"});

function imports(script) {
 const tree = ts.createSourceFile("script.ts", script, ts.ScriptTarget.Latest, true);
 assert.equal(tree.parseDiagnostics.length,0);
 const all = new Set(),runtime = new Set();
 for(const statement of tree.statements) {
  if(!(ts.isImportDeclaration(statement)||ts.isExportDeclaration(statement))||!statement.moduleSpecifier)continue;
  assert.ok(ts.isStringLiteralLike(statement.moduleSpecifier));
  const name=statement.moduleSpecifier.text;
  all.add(name);
  if(!statement.importClause?.isTypeOnly&&!statement.isTypeOnly)runtime.add(name);
 }
 return {imports:[...all],runtimeImports:[...runtime]};
}

let accepted=0,declined=0;
for(const row of fixture.cases){
 const request={...fixture.base,...row.request};
 assert.ok(requestRule(request),JSON.stringify(requestRule.errors));
 if(row.cancelled)continue;
 const called=spawnSync(worker,["--project-authored-owner"],{input:JSON.stringify(request),encoding:"utf8",timeout:5000});
 assert.equal(called.error,undefined);
 assert.equal(called.stderr,"",row.id);
 if(row.facts===null){assert.equal(called.status,75,row.id);assert.equal(called.stdout,"",row.id);declined++;continue;}
 assert.equal(called.status,0,row.id);
 const response=JSON.parse(called.stdout);
 assert.ok(responseRule(response),JSON.stringify(responseRule.errors));
 const project=JSON.parse(request.declaration);
 const pkg=JSON.parse(request.package);
 const expected={declaration:request.declaration,targets:request.targets.filter(name=>Object.hasOwn(project.targets,name)),
  packages:Object.keys({...pkg?.dependencies,...pkg?.peerDependencies,...pkg?.optionalDependencies}).sort(),...imports(request.script)};
 assert.deepEqual(response.facts,expected,row.id);
 assert.deepEqual(response.facts,row.facts,row.id);
 accepted++;
}
const invalid={...fixture.base,unexpected:1};
assert.equal(requestRule(invalid),false);
const rejected=spawnSync(worker,["--project-authored-owner"],{input:JSON.stringify(invalid),encoding:"utf8",timeout:5000});
assert.equal(rejected.status,75);
assert.equal(rejected.stdout,"");
console.log(JSON.stringify({accepted,declined,invalid:1,typescript:ts.version}));
