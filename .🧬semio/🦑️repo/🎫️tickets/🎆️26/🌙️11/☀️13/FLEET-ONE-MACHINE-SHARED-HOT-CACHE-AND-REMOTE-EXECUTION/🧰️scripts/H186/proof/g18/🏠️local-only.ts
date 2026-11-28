/** 🏠️ Contract: the replica holds nothing of a local-only path, whatever the root `.gitignore` says: its guarded matcher ignores such a path, `sharedV1` refuses it, so neither a publish nor the apply of an incoming event for it (put or delete) reaches the worktree.
 * @see ../../🚧️boundary/🧪️tests/🧫️fixtures/🔣️.json the vectors, `localOnly` */
import{expect,test}from"bun:test";
import{compileIgnoreV1,sharedV1}from"../g23/🟦️.ts";
import fixture from"../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🧪️tests/🧫️fixtures/🔣️.json"with{type:"json"};
import{guarded}from"../g16/🟦️.ts";

test("the guarded matcher and the shared verdict agree with every local-only vector, with an empty root .gitignore",()=>{
 const ignore=guarded(compileIgnoreV1(""));
 for(const row of fixture.localOnly as readonly{path:string;localOnly:boolean;note:string}[]){
  if(row.localOnly){expect(ignore.ignores(row.path,false),row.path).toBe(true);expect(sharedV1(row.path,false,ignore),row.path).toBe(false);}
  else expect(sharedV1(row.path,false,ignore),row.path).toBe(true);
 }
});
