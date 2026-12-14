import {expect,test} from "bun:test";
import rows from "./replica-book-prefix-dec13.json" with {type:"json"};
import {encoder,ReplicaBookV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📇️book/🟦️.ts";

test("the path book matches exact UTF-8 byte prefixes before and after compaction",()=>{
 const book=new ReplicaBookV1();
 book.intern("discarded");
 const ids=rows.map(({path})=>book.intern(path));
 for(const [index,row] of rows.entries())expect(book.hasPrefix(ids[index]!,encoder.encode(row.prefix))).toBe(row.matches);
 const keep=new Uint8Array(book.count);for(const id of ids)keep[id]=1;
 const remap=book.compact(keep);
 for(const [index,row] of rows.entries())expect(book.hasPrefix(remap[ids[index]!]!,encoder.encode(row.prefix))).toBe(row.matches);
 expect(book.hasPrefix(book.count,new Uint8Array())).toBe(false);
});
