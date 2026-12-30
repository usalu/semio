import {resolve} from "node:path";
const {gitSharedV1,localOnlyPathV1,litterPathV1,refusePathV1,sharedV1}=await import(resolve('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts'));
import {readFileSync} from "node:fs";
const rows=readFileSync(process.argv[2],"utf8").trimEnd().split("\n").map(line=>JSON.parse(line));
const counts={},scoped=new Map,gitKinds={};
for(const row of rows){
 const git=row.path===".git"||row.path.startsWith(".git/"),[op,sha,size]=row.operation;
 const scope=git?(gitSharedV1(row.path)?"git-allowed":"git-private"):localOnlyPathV1(row.path)?"local-only":litterPathV1(row.path)?"litter":refusePathV1(row.path)!==undefined?"path-refused":!sharedV1(row.path,false,{ignores:()=>false})?"nested-git":"worktree";
 const key=scope+"/"+op;
 counts[key]=(counts[key]??0)+1;
 const total=scoped.get(scope)??{rows:0,totalPutBytes:0,digests:new Set()};
 total.rows++;
 if(op==="put"){total.totalPutBytes+=size;total.digests.add(sha);}
 scoped.set(scope,total);
 if(git){const kind=row.path.split("/")[1]+"/"+op;gitKinds[kind]=(gitKinds[kind]??0)+1;}
}
console.log(JSON.stringify({scoped:Object.fromEntries([...scoped].map(([key,row])=>[key,{rows:row.rows,totalPutBytes:row.totalPutBytes,uniquePuts:row.digests.size}])),counts,gitKinds}));
