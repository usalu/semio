import {expect,test} from "bun:test";
import {join,parse} from "node:path";
import {uploaderSpawnOptionsV1} from "../🟦️.ts";
import vector from "./uploader-cwd.json" with {type:"json"};

test("detached uploader cwd is outside the mounted cache",async()=>{
 const root=join(parse(process.execPath).root,vector.cachePath),options=uploaderSpawnOptionsV1(root,{});
 expect(options.cwd).toBe(parse(process.execPath).root);
 const child=Bun.spawn([process.execPath,"-e","process.stdout.write(process.cwd())"],{cwd:options.cwd,stdout:"pipe",stderr:"pipe"});
 expect(await new Response(child.stdout).text()).toBe(options.cwd);
 expect(await child.exited).toBe(0);
});
