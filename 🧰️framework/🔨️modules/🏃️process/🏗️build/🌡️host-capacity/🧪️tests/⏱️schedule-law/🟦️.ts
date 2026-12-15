import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {realHostScheduleV1} from "../../🎫️gate/⏱️schedule/🟦️.ts";

const root=join(import.meta.dir,"..","..");
const guarded=["🎫️gate/🟦️.ts","🎫️gate/🤝️handover/🟦️.ts","🔼️upgrade/🟦️.ts","🎫️gate/📖️status/🟦️.ts","🎫️gate/🌱️growth-worker/🟦️.ts","🎫️gate/🔁️current-decision/🟦️.ts"];
const forbidden=/\b(setTimeout|setInterval|setImmediate|clearTimeout|clearInterval)\b|Bun\.sleep|\bDate\.now\b|timers\/promises/u;
const strip=(source:string)=>source.replace(/\/\*[\s\S]*?\*\//gu,"").replace(/^\s*\/\/.*$/gmu,"");

/** ⏱️ The gate reads time and waits only through its schedule port, so one manual schedule steps holder and requester alike.
 * @see ../../🎫️gate/⏱️schedule/🟦️.ts */
test("the gate modules call no timer or clock directly", () => {
 for(const file of guarded){
  let source:string;try{source=readFileSync(join(root,file),"utf8");}catch{continue;}
  const lines=strip(source).split("\n").flatMap((line,index)=>forbidden.test(line)?[`${file}:${index+1}`]:[]);
  expect(lines).toEqual([]);
 }
});

test("the real schedule is the only module of the gate that owns a timer", () => {
 expect(Object.keys(realHostScheduleV1).sort()).toEqual(["after","delay","every","now"]);
 expect(forbidden.test(strip(readFileSync(join(root,"🎫️gate/⏱️schedule/🟦️.ts"),"utf8")))).toBe(true);
});
