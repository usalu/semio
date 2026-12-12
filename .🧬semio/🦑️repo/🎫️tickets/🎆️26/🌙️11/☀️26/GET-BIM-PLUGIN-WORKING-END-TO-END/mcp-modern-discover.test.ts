import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "./mcp-modern-discover.schema.json" with {type:"json"};
import rows from "./mcp-modern-discover.vectors.json" with {type:"json"};
test("modern discovery vectors and schema agree",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");
 try { for(const row of rows){const r=row.result as any; const valid=Array.isArray(r.supportedVersions)&&r.supportedVersions.length>0&&Number.isInteger(r.ttlMs)&&r.ttlMs>=0&&["public","private"].includes(r.cacheScope)&&typeof r._meta?.["io.modelcontextprotocol/serverInfo"]?.name==="string"&&typeof r._meta?.["io.modelcontextprotocol/serverInfo"]?.version==="string"; const oracle=db.query("select ?1 and ?2 and ?3 and ?4 and ?5 as valid").get(Array.isArray(r.supportedVersions)&&r.supportedVersions.length>0,Number.isInteger(r.ttlMs)&&r.ttlMs>=0,["public","private"].includes(r.cacheScope),typeof r._meta?.["io.modelcontextprotocol/serverInfo"]?.name==="string",typeof r._meta?.["io.modelcontextprotocol/serverInfo"]?.version==="string") as any; expect(validate(row.result),row.name).toBe(row.valid);expect(Boolean(oracle.valid),row.name).toBe(row.valid);expect(valid,row.name).toBe(row.valid); } const source=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧭️protocol/🎯️mcp-server/🦀️.rs","utf8"); const section=source.slice(source.indexOf("fn handle_server_discover"),source.indexOf("fn handle_initialize")); for(const token of ["supportedVersions","ttlMs","cacheScope","io.modelcontextprotocol/serverInfo"])expect(section).toContain(token); const live=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧭️protocol/🧪️tests/🔬️quick/🔣️discover.json","utf8"));expect(live).toEqual(JSON.parse(readFileSync(new URL("./mcp-modern-dispatch.fixture.json",import.meta.url),"utf8"))); } finally {db.close();}
});
