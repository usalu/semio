import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {readGeneratorContractsV1,typecheckImportedOwnersV1,typecheckProducersV1} from "../🟦️.ts";

const root=dirname(fileURLToPath(import.meta.url)),fixture=join(root,"🔣️.json");

/** 🧪️ Reads one row of the SQL oracle into its type: the oracle selects a text `target`, anything else fails at the loader. */
const targetOf=(row:unknown):string=>{const target=(row as {target?:unknown}|null)?.target;if(typeof target!=="string")throw new TypeError("oracle row without a text target");return target;};
test("only contracts with a producing target can schedule imported outputs",()=>{
 const contracts=readGeneratorContractsV1(fixture),db=new Database(":memory:");
 try{
  const oracle=db.query("SELECT json_extract(value, '$.target') AS target FROM json_each(json_extract(?1, '$.generatorContracts')) WHERE json_type(value, '$.target') = 'text'").all(readFileSync(fixture,"utf8"));
  expect(contracts.map(row=>({target:row.target}))).toEqual(oracle.map(row=>({target:targetOf(row)})));
 }finally{db.close();}
 expect(contracts).toEqual([{target:"project:generate",roots:["internal"],owner:"project",inputs:["project/*"]}]);
 expect(typecheckImportedOwnersV1(root,["🔣️.json"],contracts)).toEqual(["project:generate"]);
 expect(typecheckProducersV1(root,[{file:"source.ts",specifier:"./external/item"},{file:"source.ts",specifier:"./internal/item"}],{contracts,wasm:new Map()})).toEqual([{file:"source.ts",specifier:"./internal/item",target:"project:generate"}]);
});

test("canonical taxonomy contains only definite producer targets",()=>{
 const contracts=readGeneratorContractsV1();
 expect(contracts).toHaveLength(36);
 expect(contracts.every(row=>typeof row.target==="string")).toBe(true);
});
