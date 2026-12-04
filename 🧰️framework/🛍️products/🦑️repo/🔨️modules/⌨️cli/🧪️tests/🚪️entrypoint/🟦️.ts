import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
const schema=JSON.parse(readFileSync(new URL("../../🧬️schema/🚪️entrypoint/🔣️.json",import.meta.url),"utf8")),fixture=JSON.parse(readFileSync(new URL("../../🧫️fixtures/🚪️entrypoint/🔣️.json",import.meta.url),"utf8"));
const scriptArgument=(argv:string[]):boolean=>{let index=0;while(index<argv.length){if(argv[index]==="--watch"||argv[index]!.startsWith("--cwd="))index++;else if(argv[index]==="--cwd")index+=2;else break;}return index<argv.length&&(fixture.scriptExtensions as string[]).some(extension=>argv[index]!.endsWith(extension));};
test("native entrypoint neutral routes agree with the independent SQLite oracle",()=>{
 const validate=new Ajv({strict:false}).compile(schema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);const db=new Database(":memory:");
 try{db.exec("CREATE TABLE verbs(name TEXT PRIMARY KEY)");for(const name of fixture.buildVerbs)db.query("INSERT INTO verbs VALUES (?)").run(name);
 const argumentsHead=`WITH RECURSIVE a AS (SELECT key i,value FROM json_each(?1)), prefixes(i) AS (SELECT 0 UNION ALL SELECT prefixes.i+CASE WHEN a.value IN ('--lang','--workers','--graph-policy','--tool','--repo') THEN 2 ELSE 1 END FROM prefixes JOIN a ON a.i=prefixes.i WHERE a.value IN ('--lang','--workers','--graph-policy','--tool','--repo') OR a.value LIKE '--lang=%' OR a.value LIKE '--workers=%' OR a.value LIKE '--graph-policy=%' OR a.value LIKE '--tool=%' OR a.value LIKE '--repo=%' OR a.value LIKE '--service=%'), head AS (SELECT i,value FROM a WHERE i=(SELECT MAX(i) FROM prefixes))`;
 for(const row of fixture.vectors){const selected=db.query(`${argumentsHead} SELECT CASE WHEN json_extract(?1,'$[0]')='dev' AND json_extract(?1,'$[1]')='mcp' AND json_extract(?1,'$[2]')='stdio' AND json_extract(?1,'$[3]')='os' THEN 'workspace' WHEN json_extract(?1,'$[0]')='--tool' OR json_extract(?1,'$[0]') LIKE '--tool=%' OR json_extract(?1,'$[0]') LIKE '--service=%' THEN 'build' WHEN (SELECT value FROM head)='mcp' THEN 'mcp' WHEN (SELECT value FROM head)='dashboard' AND (SELECT i FROM head)=0 THEN 'build' WHEN (SELECT value FROM head) IS NULL OR ((SELECT value FROM head) IN ('--help','-h') ) THEN 'build' WHEN EXISTS (SELECT 1 FROM verbs WHERE name=(SELECT value FROM head)) THEN 'build' ELSE 'domain' END kind`).get(JSON.stringify(row.argv)) as {kind:string};
 const testAt=db.query(`${argumentsHead} SELECT head.i FROM head WHERE head.value='test' AND EXISTS (SELECT 1 FROM a flag WHERE flag.i>head.i AND flag.value IN ('--dry-run','--affected') AND NOT EXISTS (SELECT 1 FROM a boundary WHERE boundary.i<flag.i AND boundary.value='--'))`).get(JSON.stringify(row.argv)) as {i:number}|null;
 const kind=testAt!==null?"build":row.argv[0]==="dev"||row.argv[0]==="mcp"||row.argv[0]==="dashboard"||!scriptArgument(row.argv)?selected.kind:"script";
 expect(kind,row.id).toBe(row.kind);
 const mcpAt=row.argv.indexOf("mcp"),boundary=row.argv.indexOf("--");
 const ordinary=selected.kind==="mcp"&&kind==="mcp"?row.argv.filter((_:string,index:number)=>index!==mcpAt):row.argv[0]==="dashboard"?[...fixture.dashboardArguments,...row.argv.slice(1)]:row.argv;
 const alias=testAt===null?ordinary:[...row.argv.slice(0,testAt.i),"test-file",...(row.argv.slice(testAt.i+1,boundary<0?undefined:boundary).includes("--affected")?[]:["--affected"]),...row.argv.slice(testAt.i+1)];
 expect(alias,row.id).toEqual(row.arguments);
 const native=db.query(`SELECT CASE json_extract(?1,'$[0]') WHEN 'dashboard' THEN 'dashboard' WHEN '--version' THEN 'build' WHEN '-V' THEN 'build' ELSE ?2 END kind`).get(JSON.stringify(row.argv),kind) as {kind:string};
 expect({kind:native.kind,arguments:native.kind==="dashboard"?row.argv.slice(1):alias},row.id).toEqual(row.native??{kind:row.kind,arguments:row.arguments});}

 for(const child of fixture.dashboardChildExecutables){
  const prefix=db.query("SELECT CASE lower(?1) WHEN 'repo' THEN json_array('dashboard') WHEN 'repo.exe' THEN json_array('dashboard') ELSE json_array() END prefix").get(child.executable) as {prefix:string};
  expect(JSON.parse(prefix.prefix),child.executable).toEqual(child.prefix);
 }
 for(const child of fixture.mcpBuildExecutables){
  const frontend=db.query("SELECT CASE lower(?1) WHEN 'repo-build' THEN 'repo' WHEN 'repo-build.exe' THEN 'repo.exe' ELSE ?1 END frontend").get(child.executable) as {frontend:string};
  expect(frontend.frontend,child.executable).toEqual(child.frontend);
 }
 }finally{db.close();}
});

test("the developer client starts the Rust binary produced by its declared build", async () => {
  const {default: expected} = await import("./developer-client.json");
  const {default: client} = await import("../../../💻️client/⌨️cli/📦️packages/🟦️typescript/📋️project.json");
  const {default: native} = await import("../../📦️packages/🦀️rust/📋️project.json");
  expect(client.targets.build.dependsOn).toEqual([expected.build]);
  expect(client.targets.dev.dependsOn).toEqual(["build"]);
  expect(client.targets.dev.options.command).toBe(expected.devAction);
  expect(client.targets.dev.options.cwd).toBe(native.targets["build-cli"].options.cwd);
  expect(native.targets["build-cli"].metadata.semio.rustBuildIntent.binary).toBe(expected.binary);
});
