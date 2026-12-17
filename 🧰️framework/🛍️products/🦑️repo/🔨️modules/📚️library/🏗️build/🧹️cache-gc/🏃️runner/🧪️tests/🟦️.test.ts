import {test,expect} from "bun:test";
import {mkdtemp,writeFile,readFile,rm} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {guardedCacheUnlinkV1,removeCacheTreeV1,type CacheRunnerPortsV1} from "../🟦️.ts";
test("missing native remover refuses without deleting the cache leaf",async()=>{const dir=await mkdtemp(join(tmpdir(),"semio-gc-")),file=join(dir,"item");try{await writeFile(file,"retained");await expect(guardedCacheUnlinkV1(file)).rejects.toMatchObject({code:"ERR_GUARDED_UNLINK_UNAVAILABLE"});expect(await readFile(file,"utf8")).toBe("retained");}finally{await rm(dir,{recursive:true,force:true});}});
test("cache tree removal refuses before removing an empty directory",async()=>{const dir=await mkdtemp(join(tmpdir(),"semio-gc-empty-"));try{await expect(removeCacheTreeV1(dir,{} as CacheRunnerPortsV1,"test")).rejects.toMatchObject({code:"ERR_GUARDED_UNLINK_UNAVAILABLE"});expect(await import("node:fs/promises").then(fs=>fs.readdir(dir))).toEqual([]);}finally{await rm(dir,{recursive:true,force:true});}});
