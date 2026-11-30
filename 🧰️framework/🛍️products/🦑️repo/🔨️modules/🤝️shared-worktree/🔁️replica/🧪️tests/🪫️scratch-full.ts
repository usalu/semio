/** 🪫️ Contract: a self-check step whose scratch directory is full (`ENOSPC`) is skipped and named, every other failure and every result still reaches the caller unchanged.
 * @see ../⌨️command/🟦️.ts `scratchOrSkipV1` */
import{expect,test}from"bun:test";
import{scratchOrSkipV1,skippedV1}from"../⌨️command/🟦️.ts";

const failing=(code:string):(()=>Promise<string|null>)=>async()=>{throw Object.assign(Error(`${code}: scratch`),{code});};

test("a full scratch directory skips the step instead of failing it",async()=>{
 expect(await scratchOrSkipV1(failing("ENOSPC"))).toBe(skippedV1);
});

test("results and other failures pass through unchanged",async()=>{
 expect(await scratchOrSkipV1(async()=>null)).toBeNull();
 expect(await scratchOrSkipV1(async()=>"cannot open")).toBe("cannot open");
 await expect(scratchOrSkipV1(failing("EACCES"))).rejects.toThrow("EACCES");
});
