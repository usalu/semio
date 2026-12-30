import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {parse} from "smol-toml";
import toml from "@iarna/toml";
import vectors from "./fleet-manifest-vectors.json";

test("fleet manifest retains the local dependency removals and peer description",()=>{
 const info=JSON.parse(readFileSync(resolve(import.meta.dir,"🗑️generated/fleet-manifest-candidate.json"),"utf8")) as {path:string;candidate:string};
 const path=process.env.SEMIO_FLEET_CANDIDATE==="1"?resolve(".cache/f/preserved-held",info.candidate,"payload"):resolve(info.path),text=readFileSync(path,"utf8"),value=parse(text) as any;
 expect(value).toEqual(toml.parse(text));expect(value.package.name).toBe(vectors.name);expect(value.package.description).toBe(vectors.description);
 for(const name of vectors.removed)expect(value.dependencies[name]).toBeUndefined();
 for(const name of vectors.retained)expect(value.dependencies[name]).toBeDefined();
});
