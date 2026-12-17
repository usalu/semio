import { expect, test } from "bun:test";
import rows from "./🔣️.json" with { type: "json" };
import { darwinMountedBackingKeyV1, withDarwinMountedHostBackingV1 } from "../🟦️.ts";

test("stable backing keys match the independent Python SHA-256 oracle",()=>{
 for(const row of rows)expect(darwinMountedBackingKeyV1(row),row.inode).toBe(row.expected);
 expect(darwinMountedBackingKeyV1(rows[0]!)).not.toBe(darwinMountedBackingKeyV1(rows[1]!));
});

test("the actual mounted backing owner refuses a forged image",async()=>{
 await expect(withDarwinMountedHostBackingV1({} as never,{} as never,async()=>{})).rejects.toThrow();
});
