import { expect,test } from "bun:test";
import { NameOwnedRead } from "./native-name-owned-read.ts";

test("stale, replaced and retired owned reads cannot authorize activation",()=>{
 const view={revision:1,root:1,hash:"a"}, snapshot={version:1,record:{id:5}}, read={snapshot};
 const surface={view}; const owner=new NameOwnedRead(surface,read,snapshot,view);
 expect(owner.current()).toBe(true);
 surface.view={...view}; expect(owner.current()).toBe(false); surface.view=view;
 read.snapshot={...snapshot}; expect(owner.current()).toBe(false); read.snapshot=snapshot;
 owner.retire(); expect(owner.current()).toBe(false);
 expect(new NameOwnedRead(surface,read,{...snapshot,version:2},view).current()).toBe(false);
});
