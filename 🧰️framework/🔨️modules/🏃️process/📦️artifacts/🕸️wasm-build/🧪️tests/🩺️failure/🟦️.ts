import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import corpus from "./🔣️.json" with {type:"json"};
import {createWasmFailureTailV1,wasmFailureLinesV1,WASM_FAILURE_POLICY_V1} from "../../🩺️failure/🟦️.ts";
import {reportWasmFailureV1} from "../../🟦️.ts";

/** 🩺️ A failed compiler child always says why: signal, exit status, sender and the last compiler errors, validated against SQLite's JSON reader.
 * @see ./🔣️.json */
test("the failure tail keeps the last compiler errors and the failure lines name the cause",()=>{
 const db=new Database(":memory:");
 try{for(const row of corpus.cases){
  const tail=createWasmFailureTailV1();
  for(const line of row.stdout)tail.line(line,"stdout");
  for(const line of row.stderr)tail.line(line,"stderr");
  const oracle=row.stdout.flatMap(line=>{const found=db.query("select json_extract(?1,'$.message.rendered') as text where json_valid(?1) and json_extract(?1,'$.reason')='compiler-message' and json_extract(?1,'$.message.level')='error'").get(line) as {text:string}|null;return found?[found.text]:[];});
  expect(tail.errors(),row.name).toEqual(oracle);
  expect(tail.errors(),row.name).toEqual(row.errors);
  expect(tail.stderr(),row.name).toEqual(row.stderrLines);
  const lines=wasmFailureLinesV1({label:"wasm",outcome:row.outcome,...("sender" in row?{sender:row.sender}:{}),tail});
  expect(lines[0],row.name).toBe(row.firstLine);
  expect(lines.length,row.name).toBeGreaterThan(1);
  for(const text of row.errors)expect(lines.some(line=>line.includes(text)),row.name).toBe(true);
 }}finally{db.close();}
});

test("the failure tail is bounded",()=>{
 const tail=createWasmFailureTailV1();
 for(let index=0;index<20;index++)tail.line(JSON.stringify({reason:"compiler-message",message:{level:"error",rendered:"error "+index+" "+"x".repeat(2000)}}),"stdout");
 expect(tail.errors().length).toBe(WASM_FAILURE_POLICY_V1.maximumErrors);
 expect(tail.errors().at(-1)!.startsWith("error 19 ")).toBe(true);
 expect(tail.errors().every(text=>text.length<=WASM_FAILURE_POLICY_V1.maximumErrorCharacters)).toBe(true);
});

test("the compiler runner reports a failed child through the failure lines before it propagates",async()=>{
 const written:string[]=[],tail=createWasmFailureTailV1();
 tail.line(JSON.stringify({reason:"compiler-message",message:{level:"error",rendered:"error[E0425]: cannot find value"}}),"stdout");
 await reportWasmFailureV1("wasm-report",{version:1,status:101,signal:null},tail,Date.now(),line=>written.push(line));
 await reportWasmFailureV1("wasm-report",{version:1,status:null,signal:"SIGKILL"},createWasmFailureTailV1(),Date.now(),line=>written.push(line));
 const text=written.join("\n");
 expect(text).toContain("[wasm-report] the compiler failed with exit status 101 / der Compiler schlug mit Exit-Status 101 fehl");
 expect(text).toContain("error[E0425]: cannot find value");
 expect(text).toContain("[wasm-report] the compiler was killed by SIGKILL, exit status 137");
 expect(text).toContain("the compiler printed no error / der Compiler gab keinen Fehler aus");
});
