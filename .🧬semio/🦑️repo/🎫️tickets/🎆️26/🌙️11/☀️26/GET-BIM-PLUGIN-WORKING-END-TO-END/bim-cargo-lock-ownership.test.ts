import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative, sep } from "node:path";
import { Database } from "bun:sqlite";
import { test } from "bun:test";
import { cargoLockOwnerInputsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts";
import fixture from "./bim-cargo-lock-ownership.vectors.json";

test("workspace catalog entries enter the lock closure only when a package inherits them",async()=>{
  const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","lock-owner-"));
  try {
    const manifests=new Map(Object.entries(fixture.manifests));
    for(const name of fixture.leafPackages){
      manifests.set(name+"/Cargo.toml",`[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n`);
    }
    await Promise.all([...manifests].map(async([name,source])=>{
      const path=join(root,name);
      await mkdir(dirname(path),{recursive:true});
      await writeFile(path,source,{flag:"wx"});
    }));
    using db=new Database(":memory:");
    db.exec("CREATE TABLE edge(source TEXT, target TEXT); CREATE TABLE root(name TEXT)");
    const add=db.query("INSERT INTO edge VALUES (?,?)"),seed=db.query("INSERT INTO root VALUES (?)");
    for(const [source,target] of fixture.edges)add.run(source,target);
    for(const name of fixture.roots)seed.run(name);
    const expected=db.query<{name:string},[]>("WITH RECURSIVE reach(name) AS (SELECT name FROM root UNION SELECT target FROM edge JOIN reach ON edge.source=reach.name) SELECT name FROM reach ORDER BY name").all().map(row=>row.name);
    const paths=cargoLockOwnerInputsV1(join(root,fixture.workspace),fixture.members.map(path=>join(root,path)));
    const actual=paths.map(path=>relative(root,path).split(sep).join("/")).sort();
    assert.deepEqual(actual,expected);
    assert.ok(fixture.ignored.every(path=>!actual.includes(path)));
  } finally { await rm(root,{recursive:true,force:true}); }
});

test("an explicit owner overrides the closer workspace and retains checkout Cargo overrides",async()=>{
  const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","lock-config-"));
  try{
    const manifests=new Map(Object.entries(fixture.explicit.manifests));
    for(const name of fixture.explicit.packages)manifests.set(name+"/Cargo.toml","[workspace]\n");
    for(const [name,text] of manifests){
      const path=join(root,name);
      await mkdir(dirname(path),{recursive:true});
      await writeFile(path,text,{flag:"wx"});
    }
    const [member]=fixture.explicit.members.map(path=>join(root,path));
    const paths=()=>cargoLockOwnerInputsV1(join(root,"outer","near"),[member!],root);
    assert.deepEqual(paths().map(path=>relative(root,path).split(sep).join("/")).sort(),fixture.explicit.expected);
    const original=manifests.get(fixture.explicit.members[0]!)!;
    await writeFile(member!,original.replace('workspace = "../.."','workspace = "../../../missing"'));
    assert.throws(paths,/Missing declared Cargo workspace/u);
    await writeFile(member!,original.replace("pick.workspace","undefined_alias.workspace"));
    assert.throws(paths,/Missing inherited Cargo dependency undefined_alias/u);
  }finally{await rm(root,{recursive:true,force:true});}
});
