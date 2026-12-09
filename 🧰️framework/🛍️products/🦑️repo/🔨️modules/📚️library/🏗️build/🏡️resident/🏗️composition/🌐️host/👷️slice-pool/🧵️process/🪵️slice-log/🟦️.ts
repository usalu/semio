/** 🪵️ Contract: the error stream of a slice worker is appended to a durable log in the machine state directory; the newest files are kept and a missing state directory means no log.
 * @see ../🟨️.mjs */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,readFileSync,readdirSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import vector from"./🔣️.json"with{type:"json"};
import{createSliceLogV1}from"../🟨️.mjs";

test("every chunk reaches the log, the newest files are kept and no state directory gives no log",()=>{
 const state=mkdtempSync(join(tmpdir(),"slice-log-"));
 try{
  expect(createSliceLogV1({},1)).toBeUndefined();
  let log:ReturnType<typeof createSliceLogV1>;
  for(const start of vector.starts)log=createSliceLogV1({SEMIO_MACHINE_STATE_DIRECTORY:state},100+start,()=>start);
  for(const chunk of vector.chunks)log!(chunk);
  const directory=join(state,"f","slice-log"),names=readdirSync(directory).sort();
  const oracle=JSON.parse(spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{encoding:"utf8"}).stdout);
  expect(names).toEqual(oracle.names);
  expect(readFileSync(join(directory,names.at(-1)!),"utf8")).toBe(oracle.text);
 }finally{rmSync(state,{recursive:true,force:true});}
});
