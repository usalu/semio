import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {parse} from "smol-toml";
import toml from "@iarna/toml";
import vectors from "./session-manifest-vectors.json";

test("session manifest preserves both authored classifications and peer workspace declarations",()=>{
 const info=JSON.parse(readFileSync(resolve(import.meta.dir,"🗑️generated/session-manifest-candidate.json"),"utf8")) as {path:string;candidate:string};
 const path=process.env.SEMIO_SESSION_CANDIDATE==="1"?resolve(".cache/f/preserved-held",info.candidate,"payload"):resolve(info.path),text=readFileSync(path,"utf8"),value=parse(text) as any;
 expect(value).toEqual(toml.parse(text));
 expect(value.package.name).toBe(vectors.name);expect(value.package.description).toBe(vectors.description);expect(value.package.metadata.semio.role).toBe(vectors.role);
 expect(value.package.version.workspace).toBe(vectors.workspaceVersion);expect(value.package.edition.workspace).toBe(vectors.workspaceEdition);expect(value.dependencies.serde_json.workspace).toBe(vectors.serdeJsonWorkspace);
});
