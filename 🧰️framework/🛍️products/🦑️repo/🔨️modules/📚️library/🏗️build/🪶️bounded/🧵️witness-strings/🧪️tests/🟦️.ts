/** 🧵 Process witness tables preserve their string oracle after unlink and use owner-stamped managed scratch when unlink is unavailable. */
import{expect,test}from"bun:test";
import{spawn}from"node:child_process";
import{existsSync,mkdtempSync,readdirSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{basename,join}from"node:path";
import{createInterface}from"node:readline";
import Ajv from"ajv";
import{runToolSyncV1}from"../../../../../../../../🔨️modules/🏃️process/🧰️tools/🟦️.ts";
import{scratchHomeV1}from"../../../../../../../../🔨️modules/🏃️process/🧹️scratch/🟦️.ts";
import schema from"../🧬️schema/🔣️.json" with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json" with{type:"json"};

test("a killed witness owner leaves no POSIX pathname and live descriptor reads equal Python",async()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const oracle=runToolSyncV1("python",["-I",join(import.meta.dir,"../../🧪️tests/vectors/oracle-strings.py")],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout)[0],row=fixture.cases[0]!,temporary=mkdtempSync(join(tmpdir(),"witness-test-")),child=spawn(process.execPath,[join(import.meta.dir,"child.ts"),JSON.stringify(row.texts)],{stdio:["pipe","pipe","pipe"],env:{...process.env,TMPDIR:temporary,TMP:temporary,TEMP:temporary}}),lines=createInterface({input:child.stdout})[Symbol.asyncIterator]();
 let owned:string[]=[];
 try{
  const ready=JSON.parse((await lines.next()).value);expect({ids:ready.ids,size:ready.size}).toEqual(expected);
  expect(readdirSync(temporary)).toEqual([]);const home=scratchHomeV1();owned=readdirSync(home).filter(name=>name.startsWith(`${ready.pid}-witness-`)).map(name=>join(home,name));
  if(process.platform!=="win32")expect(owned).toEqual([]);else for(const directory of owned)expect(basename(directory)).toMatch(new RegExp(`^${ready.pid}-witness-`));
  child.stdin.write("read\n");expect(JSON.parse((await lines.next()).value)).toEqual(row.texts);
  child.kill("SIGKILL");await new Promise<void>(resolve=>child.once("exit",()=>resolve()));
  if(process.platform!=="win32")expect(owned.some(existsSync)).toBe(false);
 }finally{child.kill("SIGKILL");for(const directory of owned)rmSync(directory,{recursive:true,force:true});rmSync(temporary,{recursive:true,force:true});}
});