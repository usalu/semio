/** 🔁️ The bootstrap repeats a failed rustup toolchain install as often as its schema declares; the shell function and an independent Python model agree on the vectors, and the schema declares attempts and backoff.
 * @see ../../../🐚️.sh rustup_install_with_retry
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./🔣️.json" with {type:"json"};
import bootstrapSchema from "../../../🧬️schema/🔣️.json" with {type:"json"};

const script=readFileSync(join(import.meta.dir,"../../../🐚️.sh"),"utf8");
const pinField=script.slice(script.indexOf("pin_field() {"),script.indexOf("host_pin() {")),body=script.slice(script.indexOf("rustup_install_with_retry() {"),script.indexOf("install_rustup_toolchain_with_receipt() {"));

test("the schema declares the download attempts and their backoff",()=>{
 const policy=bootstrapSchema.definitions.RustupInstallation.const;
 expect(Number(policy.downloadAttempts)).toBeGreaterThan(1);
 expect(Number(policy.downloadBackoffSeconds)).toBeGreaterThan(0);
});

test("the shell retry and the independent model decide every vector alike",()=>{
 const directory=mkdtempSync(join(tmpdir(),"rustup-retry-"));
 try{
  writeFileSync(join(directory,"rustup"),`#!/bin/sh\nn=$(cat "$COUNT" 2>/dev/null || echo 0)\nn=$((n+1))\necho $n > "$COUNT"\n[ "$n" -gt "$FAILURES" ]\nstatus=$?\n[ $status -eq 0 ] || exit 7\n`);
  chmodSync(join(directory,"rustup"),0o755);
  const model=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
  expect(model.status,model.stderr).toBe(0);
  const expected=model.stdout.trim().split("\n").map(line=>JSON.parse(line));
  const shell=vectors.cases.map((row,index)=>{
   const pins=join(directory,"pins"+index+".json"),count=join(directory,"count"+index);
   writeFileSync(pins,JSON.stringify({definitions:{RustupInstallation:{const:{downloadAttempts:row.attempts,downloadBackoffSeconds:"0"}}}})+"\n");
   const prelude="log(){ :; }\n"+pinField+"\nPINS_FILE=\"$PINS\"\n";
   const run=spawnSync("bash",["-c",prelude+body+"\nrustup_install_with_retry toolchain install x"],{env:{...process.env,PATH:`${directory}:${process.env.PATH}`,PINS:pins,COUNT:count,FAILURES:String(row.failures)}});
   const made=Number(readFileSync(count,"utf8").trim());
   return [row.name,made,run.status];
  });
  expect(shell).toEqual(expected);
  expect(shell).toEqual(vectors.cases.map(row=>[row.name,row.calls,row.status]));
 }finally{rmSync(directory,{recursive:true,force:true});}
});
