import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {checkStageV1,printReportV1} from "./typecheck-stage.ts";
const sample=setInterval(()=>{const rows=spawnSync("/bin/ps",["-axo","rss,pid,ppid,command"],{encoding:"utf8"}).stdout.split("\n").slice(1).filter(l=>Number(l.trim().split(/\s+/)[0])>600000&&/tsc|typecheck|bun/.test(l)).map(l=>l.trim().slice(0,150));console.log("H146PS "+JSON.stringify(rows));},3000);
test("H146 typecheck stage-1a slice",async()=>{try{printReportV1(await checkStageV1("stage-1a",process.cwd(),0,[0,5]));}finally{clearInterval(sample);}expect(true).toBe(true);},3000000);
