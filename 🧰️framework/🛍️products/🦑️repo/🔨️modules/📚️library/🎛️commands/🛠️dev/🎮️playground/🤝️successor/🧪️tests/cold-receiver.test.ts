import {expect,test} from "bun:test";
import {runRetainedBrowserColdV1,requireRetainedBrowserTerminalV1} from "../🟦️.ts";

test("cold browser receiver rejects an unissued request through its production module",async()=>{
 await expect(runRetainedBrowserColdV1("/invalid",{} as never,[],"a".repeat(64),async()=>{})).rejects.toThrow();
});

import {completeRetainedHostContractV1} from "../🏁️host/🟦️.ts";

test("host data roster is complete, cut-matched and cannot change captured source",()=>{
 const h="a".repeat(64),other="b".repeat(64),inventory={version:1 as const,root:"/source",entry:"entry.ts",files:[{path:"entry.ts",sha256:h,imports:{}}]},rows=[["host/Cargo.toml",h],["host/lib.rs",other]] as const;
 expect(completeRetainedHostContractV1(inventory,rows,rows).files.map(row=>row.path)).toEqual(["entry.ts","host/Cargo.toml","host/lib.rs"]);
 expect(()=>completeRetainedHostContractV1(inventory,[],[])).toThrow();
 expect(()=>completeRetainedHostContractV1(inventory,rows,rows.slice(1))).toThrow();
 expect(()=>completeRetainedHostContractV1({...inventory,files:[...inventory.files,{path:"host/lib.rs",sha256:h,imports:{}}]},rows,rows)).toThrow();
});

test("resident success requires acknowledged readiness and a clean terminal",()=>{
 const live=new AbortController();
 expect(()=>requireRetainedBrowserTerminalV1(false,{status:0,signal:null},live.signal)).toThrow();
 expect(()=>requireRetainedBrowserTerminalV1(false,{status:1,signal:null},live.signal)).toThrow();
 expect(()=>requireRetainedBrowserTerminalV1(true,{status:1,signal:null},live.signal)).toThrow();
 expect(()=>requireRetainedBrowserTerminalV1(true,{status:0,signal:null},live.signal)).not.toThrow();
 const cancelled=new AbortController();cancelled.abort(new Error("cancelled"));
 expect(()=>requireRetainedBrowserTerminalV1(false,{status:null,signal:"SIGTERM"},cancelled.signal)).toThrow("cancelled");
});
