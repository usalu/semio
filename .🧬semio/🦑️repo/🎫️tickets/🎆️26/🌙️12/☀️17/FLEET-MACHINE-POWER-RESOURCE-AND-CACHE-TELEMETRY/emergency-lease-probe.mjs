import {mkdtempSync,mkdirSync,writeFileSync} from "node:fs";import {tmpdir} from "node:os";import {join} from "node:path";
const m=await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs"),e=await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs");
const policy=m.meshPolicyV1.disk.emergency;
for(const layout of ["none","fixed.dir","fixed.dmg","receipt-only"]){
 const worktree=mkdtempSync(join(tmpdir(),"lease-")),root=join(worktree,policy.nativeRoot);
 mkdirSync(join(root,...policy.leaseDirectory),{recursive:true});
 if(layout!=="none"){const p=join(root,...policy.leasePartitionDirectory);mkdirSync(p,{recursive:true});
  if(layout==="fixed.dir"){mkdirSync(join(p,policy.leaseDirectoryBacking));}
  if(layout==="fixed.dmg"){writeFileSync(join(p,policy.leaseMountedBacking),"x");}
  if(layout==="receipt-only"){writeFileSync(join(p,policy.leaseReceipt),"{}");}}
 const ports={...e.emergencyPortsV1(policy,()=>1,process.env),free:()=>1};
 try{const r=e.emergencyCollectV1({worktree,policy,prefix:m.meshPolicyV1.disk.retainedBirthPrefix,floorBytes:2**40,targetBytes:2**41,nowMs:Date.now(),deadline:Date.now()+20000,dryRun:true},ports);
  console.log(layout,"ok",r.active,r.rows.length);
  console.log(" leases",JSON.stringify(e.emergencyLeasesV1(worktree,policy,ports,Date.now())));}
 catch(x){console.log(layout,"THROW",x.message);}
}
