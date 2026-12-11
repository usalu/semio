/** 🪵️ Contract: the service log is timestamped and size-bounded, with the policy declared in the entry schema.
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {logPolicyV1,rotateLogV1,stampLineV1,stampedWriterV1,startLogRotationV1} from "../../🟨️.mjs";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

test("the policy of the module is the policy of the schema",()=>{
 expect(JSON.parse(JSON.stringify(logPolicyV1))).toEqual(schema.definitions.Log.const);
});

test("every line, also one split over chunks, carries its UTC time; an unfinished line is written by flush",()=>{
 const lines:string[]=[],writer=stampedWriterV1(text=>lines.push(text),()=>Date.UTC(2026,11,11,1,23,39));
 writer.push("alpha\nbe");writer.push("ta\r\ngam");writer.flush();
 expect(lines).toEqual(["2026-12-11T01:23:39.000Z alpha\n","2026-12-11T01:23:39.000Z beta\n","2026-12-11T01:23:39.000Z gam\n"]);
 expect(stampLineV1(0,"x")).toBe("1970-01-01T00:00:00.000Z x");
});

test("a log above the bound is cut in place and keeps only the declared number of copies, a log below it is left alone",()=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"log-")),file=join(directory,"replica.log"),policy={...logPolicyV1,maximumBytes:100,keep:2};
 try{
  writeFileSync(file,"a".repeat(50));expect(rotateLogV1(file,policy)).toBe(false);expect(existsSync(file+".1")).toBe(false);
  for(const letter of ["b","c","d"]){writeFileSync(file,letter.repeat(101));expect(rotateLogV1(file,policy)).toBe(true);expect(statSync(file).size).toBe(0);}
  expect(readFileSync(file+".1","utf8")).toBe("d".repeat(101));expect(readFileSync(file+".2","utf8")).toBe("c".repeat(101));
  expect(existsSync(file+".3")).toBe(false);
  expect(rotateLogV1(join(directory,"missing.log"),policy)).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a platform without a log file starts no rotation, one with a file cuts it at start",()=>{
 const home=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"log-home-"));
 try{
  expect(startLogRotationV1(logPolicyV1,"linux",home)).toBeUndefined();
  const file=join(home,...logPolicyV1.files.darwin!);
  require("node:fs").mkdirSync(join(file,".."),{recursive:true});writeFileSync(file,"z".repeat(10));
  const timer=startLogRotationV1({...logPolicyV1,maximumBytes:5},"darwin",home);
  expect(timer).toBeDefined();clearInterval(timer);expect(statSync(file).size).toBe(0);expect(readFileSync(file+".1","utf8")).toBe("z".repeat(10));
 }finally{rmSync(home,{recursive:true,force:true});}
});
