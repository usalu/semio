import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import ts from "typescript";
import {fileURLToPath} from "node:url";
import schema from "../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🔣️.json";
import fixture from "./source-cut.fixture.json";
import {trustedBootstrapReadCurrentPointer} from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🔄️rotation-and-current-pointer/🟦️.ts";

const pointer={profileId:fixture.profile,generationId:fixture.generation,bundleSha256:fixture.bundle,publicationRevision:"1",sourceCutDigest:fixture.source};
const command={schema:"semio.hub.trusted-catalog-publication/v1",requestId:fixture.nonce,profileId:fixture.profile,generationId:fixture.generation,bundleSha256:fixture.bundle,expectedCurrentSha256:null,sourceCutDigest:fixture.source};
const check=(name:string,value:unknown)=>new Ajv().validate({...schema,$ref:"#/$defs/"+name},value);
test("publication schema admits a real source binding and refuses malformed claims",()=>{
 for(const [name,value] of [["TrustedCatalogCurrentPointerV1",pointer],["TrustedCatalogPublicationCommandV1",command]] as const){expect(check(name,value)).toBe(true);expect(check(name,{...value,sourceCutDigest:"bad"})).toBe(false);}
});
test("canonical native pointer retains its source identity",()=>{
 const base=fileURLToPath(new URL("../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated/",import.meta.url));
 const root=mkdtempSync(join(base,"source-pointer-"));try{const dir=join(root,"trusted-catalog");mkdirSync(dir);writeFileSync(join(dir,"current.json"),JSON.stringify(pointer)+"\n");expect(trustedBootstrapReadCurrentPointer(root)?.pointer).toEqual(pointer);}
 finally{rmSync(root,{recursive:true,force:true});}
});

test("retained publication derives its digest only inside the actual Host source scope",async()=>{
 const file=readFileSync(new URL("../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("publication.ts",file,ts.ScriptTarget.Latest,true),declaration=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="withTrustedPublicationSourceV1");if(!declaration)throw Error("Retained publication source owner missing");
 const code=ts.transpileModule(declaration.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;let calls=0;
 const run=new Function("withRetainedLocalHubSourceV1","resolve",code+";return withTrustedPublicationSourceV1")(async(_host:unknown,_control:unknown,body:Function)=>{calls++;return body({root:"/held",digest:fixture.source});},resolve);
 expect(await run({}, {}, undefined,async(digest:unknown)=>digest)).toBeUndefined();expect(calls).toBe(0);
 expect(await run({}, {}, "/held",async(digest:unknown)=>digest)).toBe(fixture.source);expect(calls).toBe(1);
 await expect(run({}, {}, "/different",async()=>true)).rejects.toThrow();expect(calls).toBe(2);
});

test("four-package retained owner routes publication through the source-bound singleton",async()=>{
 const {trustedBootstrapSelectPackages}=await import("../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts");
 const selected=trustedBootstrapSelectPackages("stdio,gis,space,process");expect(selected.map(row=>row.pluginId).sort()).toEqual(["gis","process","space","stdio"]);
 const owner=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),material=readFileSync(new URL("../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts",import.meta.url),"utf8"),publication=readFileSync(new URL("../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts",import.meta.url),"utf8");
 expect(owner).toContain("withRetainedMaterializedTrustedCatalogBundleV1(host,context.control,selection");
 expect(material).toContain("validateAndPublishTrustedStdioGisCandidate(host,phase,receipt,undefined,sourceRoot)");
 expect(publication).toContain("withTrustedPublicationSourceV1(host,phaseControl,sourceRoot");expect(publication).toContain("publishTrustedBootstrapCurrent(host,actual,receipt,validationRoot,expectedCurrent,sourceCutDigest)");
});
