#!/usr/bin/env bun
import {appendFileSync,existsSync,writeFileSync} from "node:fs";
import {spawn} from "node:child_process";
const args=process.argv.slice(2),mode=process.env.MANAGED_FIXTURE_MODE,trace=process.env.MANAGED_FIXTURE_TRACE;
appendFileSync(trace,args.join(" ")+"\n");
if(args[1]==="setup"){writeFileSync(trace+".installed","");process.exit(0);}
if(mode==="present"||mode==="missing"&&existsSync(trace+".installed"))process.exit(0);
if(mode==="missing")process.exit(1);
if(mode==="unusable")process.exit(2);
if(process.env.MANAGED_FIXTURE_DIRECT_ONLY==="1"){writeFileSync(trace+".child",String(process.pid));setInterval(()=>{},1000);}else{
const child=spawn(process.execPath,["-e","setInterval(()=>{},1000)"],{stdio:"ignore"});
writeFileSync(trace+".child",String(child.pid));
setInterval(()=>{},1000);
}
