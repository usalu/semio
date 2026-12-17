import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {join} from "node:path";
import {emergencyCollectV1,emergencySiblingV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs";
import authoring from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./mesh-native-image-ownership.json" with {type:"json"};

test("the mesh leaves the Native Rust store and its retained generation to their owner",()=>{
 const workspace=process.cwd(),parent=join(workspace,".cache","b"),disk=authoring.definitions.Policy.const.disk;
 const policy={...disk.emergency,trees:[]},prefix=disk.retainedBirthPrefix;
 const partitions=fixture.partitions.map(row=>({...row,path:join(parent,row.leaf)}));
 const siblings=fixture.siblings.map(row=>{
  const id=emergencySiblingV1(join(parent,row.leaf),row.stamp,prefix,policy.identityDigestCharacters);
  return {...row,id,path:join(parent,id)};
 });
 const known=new Set([...partitions,...siblings].map(row=>row.path));
 const result=emergencyCollectV1({worktree:workspace,policy,prefix,floorBytes:24*2**30,targetBytes:32*2**30,
  nowMs:Date.now(),deadline:Date.now()+5000,dryRun:true},{
  free:()=>20*2**30,open:()=>[],mounts:()=>[],self:[],exists:path=>known.has(path),realpath:path=>path,
  list:path=>path===parent?siblings.map(row=>({name:row.id,isDirectory:()=>true})):[],
  stamp:path=>siblings.find(row=>row.path===path)?.stamp??"42:203:16877",
  device:()=>42,size:()=>({bytes:1024,files:1}),
 } as Parameters<typeof emergencyCollectV1>[1]);
 const db=new Database(":memory:");
 try{
  const oracle=db.query("SELECT ?1='p' AS candidate"),eligible=new Set(result.rows.filter(row=>row.state==="would-remove").map(row=>row.id));
  for(const row of [...partitions,...siblings]){
   expect({candidate:Number(eligible.has(row.id))},row.id).toEqual(oracle.get(row.leaf));
   expect(eligible.has(row.id),row.id).toBe(row.candidate);
  }
  expect(policy.leaseDirectory).toEqual(fixture.leaseDirectory);
 }finally{db.close();}
});
