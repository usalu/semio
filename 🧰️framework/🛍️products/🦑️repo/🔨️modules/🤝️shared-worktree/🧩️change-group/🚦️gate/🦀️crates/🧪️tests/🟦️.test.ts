/** 🧪️ The owner of a file, its direct dependents and the gaps of a lock, over the shared vectors (the lock gaps are also read by the Python oracle).
 * @see ../🟦️.ts */
import {describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {rustCrateOfPathV1,rustDirectDependentsV1} from "../../../../../📚️library/🏗️build/🦀️rust-change/🟦️.ts";
import {gateLockGapsV1,gateLockLineV1,gateNeighbourhoodV1,type GateTreeV1} from "../🟦️.ts";
import vectors from "./🧫️fixtures/🔣️.json";

const treeOf=(files:Record<string,string>):GateTreeV1=>({
 text:path=>files[path],
 manifests:()=>Object.keys(files).filter(path=>path.endsWith("Cargo.toml")),
 entries:directory=>[...new Map(Object.keys(files).filter(path=>directory===""||path.startsWith(directory+"/")).map(path=>{const rest=path.slice(directory===""?0:directory.length+1),at=rest.indexOf("/");return [at<0?rest:rest.slice(0,at),at>=0] as const;}))].map(([name,folder])=>({name,directory:folder})),
});

describe("crates",()=>{
 test.each(vectors.neighbourhood)("$id",row=>{
  const graph=gateNeighbourhoodV1(row.paths,treeOf(vectors.tree)),found=rustCrateOfPathV1(row.paths[0]!,graph)!;
  expect([found.crate,graph.directories.get(found.crate),rustDirectDependentsV1(graph,found.crate)]).toEqual([row.owner,row.directory,row.dependents]);
 });
 test.each(vectors.locks)("lock: $id",row=>{
  const files:Record<string,string>={...vectors.tree,...row.lock===null?{}:{"w/Cargo.lock":row.lock}};
  expect(gateLockGapsV1("w/Cargo.toml",treeOf(files))).toEqual(row.gaps as never);
 });
 test("the missing line is named",()=>{
  expect(gateLockLineV1({manifest:"m",lock:"l",crate:"alpha",dependency:"base"})).toBe('"base" in the dependencies of alpha');
  expect(gateLockLineV1({manifest:"m",lock:"l",crate:"base"})).toBe('[[package]] name = "base"');
 });
 test("the Python oracle agrees with the lock vectors",()=>{
  const ran=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️fixtures","🔣️.json")],{encoding:"utf8"});
  expect([ran.stderr,JSON.parse(ran.stdout)]).toEqual(["",{cases:vectors.locks.length,failures:[]}]);
 });
});
