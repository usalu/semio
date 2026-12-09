import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {TOOLS_RUNTIME_FILE_V1,TOOLS_RUNTIME_SOURCE_V1,toolsRuntimeSubsetV1,toolsRuntimeTextV1} from "../../🗜️runtime/🟦️.ts";

const runtime=JSON.parse(readFileSync(TOOLS_RUNTIME_FILE_V1,"utf8"));

test("the checked-in runtime subset is exactly what the generator writes from the full registry",()=>{
 expect(readFileSync(TOOLS_RUNTIME_FILE_V1,"utf8")).toBe(toolsRuntimeTextV1());
 expect(runtime).toEqual(toolsRuntimeSubsetV1());
});

test("the subset digest and size are those of the full registry bytes and the ids are its tools",()=>{
 const bytes=readFileSync(TOOLS_RUNTIME_SOURCE_V1);
 expect(runtime.sha256).toBe(createHash("sha256").update(bytes).digest("hex"));
 expect(runtime.bytes).toBe(bytes.length);
 expect(runtime.tools).toEqual(JSON.parse(bytes.toString("utf8")).tools.map((tool:{id:string})=>tool.id));
 expect(runtime.tools).toContain("python");
});
