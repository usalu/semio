import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createStageCargoCaptureV1,stageCargoFailureLinesV1,stageCargoIngressV1,STAGE_CARGO_PROTOCOL_V1} from "../🟦️.ts";
import fixture from "./retention.json" with {type:"json"};

test("bounded Cargo capture retains failure and run evidence while streaming all text",()=>{
 const lines:string[]=[],capture=createStageCargoCaptureV1(["check"],line=>lines.push(line));
 capture.feed("stdout",Buffer.from(fixture.reference+"\n"));
 capture.feed("stderr",Buffer.from(fixture.error+"\n"));
 for(let i=0;i<fixture.noiseCount;i++)capture.feed("stderr",Buffer.from("[capacity] waiting "+i+"\n"));
 const output=capture.finish();
 expect(lines.length).toBe(fixture.noiseCount+2);
 expect(Buffer.byteLength(output.output)).toBeLessThanOrEqual(STAGE_CARGO_PROTOCOL_V1.maximumTailBytes+Buffer.byteLength(fixture.reference)+512);
 const failure=stageCargoFailureLinesV1({status:1,...output},"en").join("\n");
 expect(failure).toContain(fixture.referencePath);expect(failure).toContain(fixture.error);
 expect(failure).not.toContain("[capacity] waiting");
});

test("separate UTF-8 decoders preserve split scalars and line boundaries",()=>{
 const lines:string[]=[],capture=createStageCargoCaptureV1(["test"],line=>lines.push(line));
 const snow=Buffer.from("雪");capture.feed("stdout",snow.subarray(0,1));capture.feed("stderr",Buffer.from("other\n"));capture.feed("stdout",Buffer.concat([snow.subarray(1),Buffer.from("man\n")]));
 const output=capture.finish();expect(lines).toEqual(["other","雪man"]);expect(output.output).toContain("雪man");expect(output.output).not.toContain("�");
});

test("large human lines stream in bounded fragments and disclose the complete inner run log",()=>{
 const lines:string[]=[],capture=createStageCargoCaptureV1(["generate-lockfile"],line=>lines.push(line)),text="雪".repeat(fixture.largeRepeats);
 capture.feed("stdout",Buffer.from(fixture.reference+"\n"+text+"\n"));
 const output=capture.finish();expect(lines.slice(1).join("")).toBe(text);
 expect(lines.slice(1).every(line=>Buffer.byteLength(line)<=STAGE_CARGO_PROTOCOL_V1.maximumLineBytes+3)).toBe(true);
 expect(output.truncated).toBe(true);expect(stageCargoFailureLinesV1({status:1,...output},"en").join("\n")).toContain("inner run log has the complete output");
 expect(Buffer.byteLength(output.output)).toBeLessThanOrEqual(STAGE_CARGO_PROTOCOL_V1.maximumTailBytes+Buffer.byteLength(fixture.reference)+512);
});

test("metadata keeps its exact complete payload and JSON messages stay whole",()=>{
 const metadata=createStageCargoCaptureV1(["metadata"],()=>{}),text="x".repeat(fixture.metadataRepeats);
 metadata.feed("stdout",Buffer.from(text.slice(0,100)));metadata.feed("stderr",Buffer.from("progress\n"));metadata.feed("stdout",Buffer.from(text.slice(100)+"\n"));expect(metadata.finish().output).toBe("progress\n"+text+"\n");
 const lines:string[]=[],json=createStageCargoCaptureV1(["check","--message-format=json"],line=>lines.push(line)),message=JSON.stringify({message:text});
 json.feed("stdout",Buffer.from(message+"\n"));const result=json.finish();expect(lines).toEqual([message]);expect(Buffer.byteLength(result.output)).toBeLessThanOrEqual(STAGE_CARGO_PROTOCOL_V1.maximumTailBytes+512);
});


test("oversized noise remains noise across all fragments and the diagnostic tail is not displaced by notice",()=>{
 const capture=createStageCargoCaptureV1(["check"]);capture.feed("stdout",Buffer.from(fixture.reference+"\n"));
 for(let i=0;i<STAGE_CARGO_PROTOCOL_V1.tailLines;i++)capture.feed("stderr",Buffer.from("error-line-"+i+"\n"));
 capture.feed("stderr",Buffer.from("[capacity] waiting "+"x".repeat(STAGE_CARGO_PROTOCOL_V1.maximumLineBytes*2)+"\n"));
 const result=capture.finish(),lines=stageCargoFailureLinesV1({status:1,...result},"en");
 const db=new Database(":memory:");try{db.run("create table observed (position integer, line text, noise integer)");const put=db.query("insert into observed values (?,?,?)");for(let i=0;i<STAGE_CARGO_PROTOCOL_V1.tailLines;i++)put.run(i,"error-line-"+i,0);put.run(STAGE_CARGO_PROTOCOL_V1.tailLines,"[capacity] waiting",1);const expected=(db.query("select line from observed where noise=0 order by position desc limit ?").all(STAGE_CARGO_PROTOCOL_V1.tailLines) as {line:string}[]).reverse().map(row=>row.line);expect(lines.filter(line=>line.startsWith("error-line-"))).toEqual(expected);}finally{db.close();}
 expect(lines.some(line=>line.startsWith("xxxxx"))).toBe(false);expect(lines.at(-1)).toContain("inner run log has the complete output");
});


test("real Cargo ingress streams child output and cancellation settles",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"cargo-ingress-")),old=process.env.SEMIO_REPO_BINARY,lines:string[]=[];
 writeFileSync(join(root,"cargo"),`if(process.argv.includes("pause")){setTimeout(()=>{},5000)}else{process.stdout.write("first\\n");process.stderr.write("error: marker\\n");process.exitCode=1;}`);
 process.env.SEMIO_REPO_BINARY=process.execPath;
 const base={root,overlay:root,store:"shared",configuration:"prototype",environment:{...process.env,SEMIO_LAND_RUST_DOOR:"overlay"},line:(value:string)=>lines.push(value)};
 try{
  const failed=await stageCargoIngressV1({...base,arguments:["check"]});expect(failed.status).toBe(1);expect(lines).toContain("first");expect(lines).toContain("error: marker");expect(stageCargoFailureLinesV1(failed,"en").join("\n")).toContain("error: marker");
  const stop=new AbortController(),timer=setTimeout(()=>stop.abort(),100);
  try{await expect(stageCargoIngressV1({...base,arguments:["check","pause"],signal:stop.signal})).rejects.toThrow();}finally{clearTimeout(timer);}
 }finally{if(old===undefined)delete process.env.SEMIO_REPO_BINARY;else process.env.SEMIO_REPO_BINARY=old;rmSync(root,{recursive:true,force:true});}
},10000);


test("multi-megabyte progress keeps only a bounded summary and preserves the earlier error",()=>{
 const capture=createStageCargoCaptureV1(["check"]);capture.feed("stdout",Buffer.from(fixture.reference+"\n"));capture.feed("stderr",Buffer.from(fixture.error+"\n"));
 const progress=Buffer.from(("[capacity] waiting "+"x".repeat(60)+"\n").repeat(80000));expect(progress.length).toBeGreaterThan(5000000);capture.feed("stderr",progress);
 const result=capture.finish(),failure=stageCargoFailureLinesV1({status:1,...result},"en").join("\n");expect(result.truncated).toBe(true);expect(Buffer.byteLength(result.output)).toBeLessThanOrEqual(STAGE_CARGO_PROTOCOL_V1.maximumTailBytes+Buffer.byteLength(fixture.reference)+1);expect(failure).toContain(fixture.error);expect(failure).toContain(fixture.referencePath);
});

test("non-build commands keep full output",()=>{
 for(const name of ["run","bench","unknown"]){const text="x".repeat(fixture.metadataRepeats),capture=createStageCargoCaptureV1([name]);capture.feed("stdout",Buffer.from(text));expect(capture.finish().output).toBe(text);}
});
