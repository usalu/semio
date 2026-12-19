/** 🛫️ The bootstrap trusts an installed toolchain offline only when its pin is dated or versioned and every pinned component and target is installed; the shell function and an independent Python model agree on the vectors.
 * @see ../../../🐚️.sh rust_toolchain_satisfied
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./🔣️.json" with {type:"json"};

const script=readFileSync(join(import.meta.dir,"../../../🐚️.sh"),"utf8");
const body=script.slice(script.indexOf("rust_toolchain_satisfied() {"),script.indexOf("install_rustup_toolchain_with_receipt() {"));

test("the shell check and the independent model decide every vector alike",()=>{
 const bin=mkdtempSync(join(tmpdir(),"rustup-offline-"));
 try{
  writeFileSync(join(bin,"rustup"),`#!/bin/sh\nfor a in "$@"; do last="$a"; done\ncase " ${vectors.installed.join(" ")} " in *" $last "*) ;; *) echo "error: toolchain '$last' is not installed" >&2; exit 1;; esac\ncase "$1" in component) printf '%s\\n' ${vectors.components.join(" ")};; target) printf '%s\\n' ${vectors.targets.join(" ")};; esac\n`);
  chmodSync(join(bin,"rustup"),0o755);
  const shell=vectors.cases.map(row=>spawnSync("bash",["-c",`${body}\nrust_toolchain_satisfied "$@"`,"check",...row.arguments],{env:{...process.env,PATH:`${bin}:${process.env.PATH}`}}).status===0);
  const model=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
  expect(model.status,model.stderr).toBe(0);
  expect(shell).toEqual(vectors.cases.map(row=>row.satisfied));
  expect(JSON.parse(model.stdout)).toEqual(vectors.cases.map(row=>row.satisfied));
 }finally{rmSync(bin,{recursive:true,force:true});}
});
