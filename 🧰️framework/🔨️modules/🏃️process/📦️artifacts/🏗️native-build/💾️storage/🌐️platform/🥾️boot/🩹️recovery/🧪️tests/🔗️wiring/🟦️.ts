import{expect,test}from"bun:test";
import{stable}from"../../../../../🌱️birth/🧾️claim-records/🟦️.ts";

test("creator claim identities compare by inode and mode only",()=>{
 const row={dev:"4141",ino:"424182066",mode:16877};
 expect(stable(row,{...row,dev:"4242"})).toBe(true);expect(stable(row,row)).toBe(true);
 expect(stable(row,{...row,ino:"424182067"})).toBe(false);expect(stable(row,{...row,mode:16832})).toBe(false);
});
