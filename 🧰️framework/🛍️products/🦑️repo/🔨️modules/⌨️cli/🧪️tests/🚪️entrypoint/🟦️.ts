import {rootCommandHelpV1,rootCommandRegistryV1} from "../../../📚️library/🎛️commands/🗂️registry/🟦️.ts";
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
 const testRoute=db.query(`${argumentsHead},
   tokens(i, literal) AS (
     SELECT head.i+1, 0 FROM head WHERE head.value='test'
     UNION ALL
     SELECT t.i + CASE WHEN NOT t.literal AND a.value IN ('--lang','--workers','--graph-policy','--tool') THEN 2 ELSE 1 END,
            t.literal OR a.value='--'
       FROM tokens t JOIN a ON a.i=t.i
   ), operands AS (
     SELECT a.value, t.literal,
       CASE WHEN t.literal THEN 'operand'
            WHEN a.value='--' THEN 'boundary'
            WHEN a.value IN ('--json','--bail','--local','--remote-only') THEN 'option'
            WHEN a.value IN ('--lang','--workers','--graph-policy','--tool')
              THEN CASE WHEN EXISTS (SELECT 1 FROM a following WHERE following.i=a.i+1) THEN 'option' ELSE 'invalid' END
            WHEN a.value GLOB '--lang=*' OR a.value GLOB '--workers=*' OR a.value GLOB '--graph-policy=*' OR a.value GLOB '--tool=*' THEN 'option'
            ELSE 'operand' END AS kind
       FROM tokens t JOIN a ON t.i=a.i
   ) SELECT head.i FROM head WHERE head.value='test' AND (
     EXISTS (SELECT 1 FROM a flag WHERE flag.i>head.i AND flag.value IN ('--dry-run','--affected')
             AND NOT EXISTS (SELECT 1 FROM a boundary WHERE boundary.i<flag.i AND boundary.value='--'))
     OR (NOT EXISTS (SELECT 1 FROM operands WHERE kind='invalid' OR (kind='operand' AND
           (value='' OR instr(value,'://') OR (NOT literal AND value GLOB '-*'))))
         AND EXISTS (SELECT 1 FROM operands WHERE kind='boundary' OR (kind='operand' AND
           (instr(value,'/') OR instr(value,char(92)) OR instr(value,'.')))))
   )`);
 for(const row of fixture.vectors){const selected=db.query(`${argumentsHead} SELECT CASE WHEN json_extract(?1,'$[0]')='dev' AND json_extract(?1,'$[1]')='mcp' AND json_extract(?1,'$[2]')='stdio' AND json_extract(?1,'$[3]')='os' THEN 'workspace' WHEN json_extract(?1,'$[0]')='--tool' OR json_extract(?1,'$[0]') LIKE '--tool=%' OR json_extract(?1,'$[0]') LIKE '--service=%' THEN 'build' WHEN (SELECT value FROM head)='mcp' AND NOT EXISTS (SELECT 1 FROM a WHERE i<(SELECT i FROM head) AND (value='--lang' OR value LIKE '--lang=%')) THEN 'mcp' WHEN (SELECT value FROM head)='dashboard' AND (SELECT i FROM head)=0 THEN 'build' WHEN (SELECT value FROM head) IS NULL OR ((SELECT value FROM head) IN ('--help','-h') ) THEN 'build' WHEN EXISTS (SELECT 1 FROM verbs WHERE name=(SELECT value FROM head)) THEN 'build' ELSE 'domain' END kind`).get(JSON.stringify(row.argv)) as {kind:string};
 const testAt=testRoute.get(JSON.stringify(row.argv)) as {i:number}|null;
 const kind=testAt!==null?"build":row.argv[0]==="dev"||row.argv[0]==="mcp"||row.argv[0]==="dashboard"||!scriptArgument(row.argv)?selected.kind:"script";
 expect(kind,row.id).toBe(row.kind);
 const mcpAt=row.argv.indexOf("mcp"),boundary=row.argv.indexOf("--");
 const ordinary=selected.kind==="mcp"&&kind==="mcp"?row.argv.filter((_:string,index:number)=>index!==mcpAt):row.argv[0]==="dashboard"?[...fixture.dashboardArguments,...row.argv.slice(1)]:row.argv;
 const alias=testAt===null?ordinary:[...row.argv.slice(0,testAt.i),"test-file",...(row.argv.slice(testAt.i+1,boundary<0?undefined:boundary).includes("--affected")?[]:["--affected"]),...row.argv.slice(testAt.i+1)];
 expect(alias,row.id).toEqual(row.arguments);
 const native=db.query(`WITH RECURSIVE a AS (SELECT key i,value FROM json_each(?1)), prefixes(i) AS (SELECT 0 UNION ALL SELECT prefixes.i+CASE WHEN a.value IN ('--lang','--repo') THEN 2 ELSE 1 END FROM prefixes JOIN a ON a.i=prefixes.i WHERE a.value IN ('--lang','--repo') OR a.value LIKE '--lang=%' OR a.value LIKE '--repo=%'), head AS (SELECT i,value FROM a WHERE i=(SELECT MAX(i) FROM prefixes)) SELECT CASE WHEN (SELECT value FROM head) IN ('dashboard','mcp') THEN (SELECT value FROM head) WHEN json_extract(?1,'$[0]') IN ('--version','-V') THEN 'build' ELSE ?2 END kind, (SELECT i FROM head) position`).get(JSON.stringify(row.argv),kind) as {kind:string;position:number|null};
 const nativeArgs=(native.kind==="dashboard"||native.kind==="mcp")&&native.position!==null?row.argv.filter((_:string,index:number)=>index!==native.position):alias;
 const at=native.position??0, command=row.argv[at];
 const workspace=native.kind==="domain" && (db.query("SELECT EXISTS (SELECT 1 FROM json_each(?1) WHERE value=?2) hit")
   .get(JSON.stringify(fixture.workspaceCommands),command??null) as {hit:number}).hit===1;
 const script=native.kind==="domain" && scriptArgument(row.argv.slice(at));
 const journeys=command==="journeys";
 if(row.workspaceHelp!==undefined)expect(rootCommandHelpV1(rootCommandRegistryV1(),row.argv,{}),row.id).toBe(row.workspaceHelp);
 if(row.workspacePrefix!==undefined){
   const language=row.argv[at-1].replace(/^--lang=/u,"");
   expect({width:at,language},row.id).toEqual(row.workspacePrefix);
 }
 const dispatched=journeys?[...row.argv.slice(0,at),...fixture.journeysArguments,...row.argv.slice(at+1)]:nativeArgs;
 expect({kind:journeys?"build":script?"script":workspace?"workspace":native.kind,arguments:dispatched},row.id).toEqual(row.native??{kind:row.kind,arguments:row.arguments});}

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

test("workspace script help identifies the unmodified root invocation", async () => {
 const {default: cases}=await import("../../🧫️fixtures/🚪️entrypoint/workspace-script-help.json");
 for(const {argv,workspace,windowsWorkspace} of cases){
  const [script,...words]=argv;
  const expected=process.platform==="win32"?windowsWorkspace??workspace:workspace;
  const local=process.platform==="win32"?script!.replaceAll("\\","/"):script;
  expect((local==="📜️script.ts"||local==="./📜️script.ts")&&words.length>0).toBe(expected);
  if(workspace)expect(rootCommandHelpV1(rootCommandRegistryV1(),words,{SEMIO_LANGUAGE:"en"})).toContain("Usage:");
 }
});
