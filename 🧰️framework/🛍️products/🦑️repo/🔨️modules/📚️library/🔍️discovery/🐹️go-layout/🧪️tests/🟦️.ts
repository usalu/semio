import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {canonicalGoLayoutFromTaxonomyV1,readCanonicalGoLayoutV1} from "../🟦️.ts";
import {taxonomyFileKindFilenamesV1,taxonomySingleFileKindFilenameV1} from "../../📄️file-kind-query/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "../🧫️fixtures/🔣️.json" with {type:"json"};
import {canonicalGoPlan} from "../../../🧪️testing/🐹️go-plan/🟦️.ts";
import {taxonomyWorkspaceRoot} from "../../🧭️workspace-taxonomy-locator/🟦️.ts";
import {dirname,join} from "node:path";

test("cold workspace bootstrap domains compile in the launcher package through the authored taxonomy",()=>{
 const root=taxonomyWorkspaceRoot();expect(root).not.toBeNull();const module=join(root!,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️packages/🐹️go"),plan=canonicalGoPlan(module);
 for(const domain of["📦️workspaces","📦️workspace-namespace"]){const source=join(module,domain,"🐹️.go"),entries=Object.entries(plan.sourceReplacements).filter(([,value])=>value===source);expect(entries.length,domain).toBe(1);expect(dirname(entries[0]![0]),domain).toBe(module);}
});

test("the dated MCP repository ticket resource compiles in the canonical server package",()=>{
 const root=taxonomyWorkspaceRoot();
 expect(root).not.toBeNull();
 const module=join(root!,"🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp");
 const source=join(module,"🗄️repository","🎫️ticket","🐹️.go");
 const entries=Object.entries(canonicalGoPlan(module).sourceReplacements).filter(([,value])=>value===source);
 expect(entries.map(([target])=>dirname(target))).toEqual([module]);
});

test("minimal authored Go layout agrees with neutral Ajv and independent SQLite constraints",()=>{
 const input=new Ajv({strict:true}).compile(schema.$defs.Input),layout=new Ajv({strict:true}).compile(schema.$defs.Layout),db=new Database(":memory:");try{for(const row of fixture.cases){const data=row.data as any,kind=data.testAdapterFileKinds?.[schema.$defs.Protocol.const.languageDirectory],selected={testsDirectory:data.testsDirName,fixturesDirectory:data.testFixturesDirName,oraclesDirectory:data.testOraclesDirName,packagesDirectory:data.packagesDirName,fileKind:data.fileKinds?.[kind],sourceDirectoryNames:data.semanticDirectoryMemberKinds?.[schema.$defs.Protocol.const.sourceDirectoryKind]?.memberNames},opaque=[selected.fixturesDirectory,selected.oraclesDirectory,selected.packagesDirectory],wire=JSON.stringify(selected),allowed=db.query("SELECT (SELECT count(*)=count(DISTINCT value) FROM json_each(?2)) AND NOT EXISTS(SELECT 1 FROM json_each(?2) WHERE value=json_extract(?1,'$.testsDirectory')) AND NOT EXISTS(SELECT 1 FROM json_each(?1,'$.sourceDirectoryNames') WHERE value=json_extract(?1,'$.testsDirectory') OR value IN(SELECT value FROM json_each(?2))) AND (SELECT count(*)=count(DISTINCT value) FROM json_each(?1,'$.sourceDirectoryNames')) allowed").get(wire,JSON.stringify(opaque))as{allowed:number},accepted=Boolean(input(selected)&&allowed.allowed);expect(accepted,row.id).toBe(row.accepted);if(!accepted){expect(()=>canonicalGoLayoutFromTaxonomyV1(data),row.id).toThrow();continue;}const actual=canonicalGoLayoutFromTaxonomyV1(data);expect(layout(actual),JSON.stringify(layout.errors)).toBe(true);expect(actual.sourceDirectoryNames).toEqual(row.names);const expected=db.query("SELECT json_extract(?1,'$.fileKind.emoji')||json_extract(?1,'$.fileKind.extensionChains[0]') filename").get(wire)as{filename:string};expect(actual.implementationFilename).toBe(expected.filename);expect(actual.opaqueDirectoryNames).toEqual(opaque);expect(taxonomyFileKindFilenamesV1(kind,data)).toEqual([expected.filename]);expect(taxonomySingleFileKindFilenameV1(kind,data)).toBe(expected.filename);}}finally{db.close();}
});
test("thin Go query retains exact full canonical taxonomy output and shared filename semantics",async()=>{
 const {loadCatalogTaxonomy,canonicalFilenameForKind,canonicalFilenamesForKind}=await import("../../🔐️taxonomy-authority/🟦️.ts"),data=loadCatalogTaxonomy(),language=schema.$defs.Protocol.const.languageDirectory,kind=data.testAdapterFileKinds[language]!,names=data.semanticDirectoryMemberKinds[schema.$defs.Protocol.const.sourceDirectoryKind]!.memberNames;
 const expected={testsDirectory:data.testsDirName,implementationFilename:canonicalFilenameForKind(kind,data),packagesDirectory:data.packagesDirName,languageDirectory:language,opaqueDirectoryNames:[data.testFixturesDirName,data.testOraclesDirName,data.packagesDirName],sourceDirectoryNames:names};expect(readCanonicalGoLayoutV1()).toEqual(expected);expect(canonicalGoLayoutFromTaxonomyV1(data)).toEqual(expected);expect(taxonomyFileKindFilenamesV1(kind,data)).toEqual(canonicalFilenamesForKind(kind,data));expect(new Set(names).size).toBe(names.length);
 const owner=readFileSync(new URL("../../../🧪️testing/🐹️go-plan/🟦️.ts",import.meta.url),"utf8");expect(owner).toContain('"../../🔍️discovery/🐹️go-layout/🟦️.ts"');expect(owner).not.toContain("taxonomy-authority");expect(owner).toContain("export async function runCanonicalGoBuild(");expect(owner).toContain('JSON.stringify({Replace:plan.replacements})');
});
