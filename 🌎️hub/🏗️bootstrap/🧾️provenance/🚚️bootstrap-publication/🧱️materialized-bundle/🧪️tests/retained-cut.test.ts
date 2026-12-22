import{expect,test}from"bun:test";
import{readFileSync}from"node:fs";
import ts from"typescript";
const read=(path:string)=>readFileSync(new URL(path,import.meta.url),"utf8"),body=(source:string,name:string)=>{const tree=ts.createSourceFile("x.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text===name);if(!node||!ts.isFunctionDeclaration(node))throw Error("Actual owner required: "+name);return node;};
test("neutral retained packet reads resolve and authenticate in the cut while stores stay the workspace's",()=>{
 const source=read("../../../📦️cargo/📥️reading/🟦️.ts"),node=body(source,"withTrustedCargoCompilationPacketsV1"),text=node.getText(),last=node.parameters.at(-1)!;
 expect(last.name.getText()).toBe("source");expect(last.initializer?.getText()).toBe("workspace");
 for(const token of["new CurrentPhysicalOwnerV1(source,","receiptBytes,source,plan.reference","resolve(source,path)","resolve(source)!==source","authority.repositoryRoot!==workspace","withRepositoryCompilerStoreV1(workspace,","withRepositoryCacheStoreV1(workspace,","withRepositoryArtifactGroupV1({workspace,"])expect(text).toContain(token);
 expect(text).not.toContain("new CurrentPhysicalOwnerV1(workspace");expect(text).not.toContain("resolve(workspace,path)");expect(text).not.toContain("receiptBytes,workspace,");
});
test("neutral retained catalog threads the cut into the packet read and the GIS cold-map laws",()=>{
 const catalog=read("../🟦️.ts"),packets=body(catalog,"withMaterializedTrustedCatalogStrategyV1").getText(),publication=body(catalog,"withRetainedCatalogPublicationV1").getText(),production=body(catalog,"withRetainedMaterializedTrustedCatalogProductionV1").getText();
 expect(packets).toContain("},resolve(sourceRoot))");expect(publication).toContain("validateAndPublishTrustedStdioGisCandidate(host,phase,receipt,undefined,sourceRoot,value=>");expect(production).toContain("consume(receipt,phase,source.root)");
 const owner=read("../../🟦️.ts"),candidate=body(owner,"validateAndPublishTrustedStdioGisCandidate").getText();expect(candidate).toContain("proveTrustedGisColdMapComponentV1(invocation,control,repoRoot,receipt,sourceRoot)");
 const proof=body(read("../../🗺️gis-proofs-and-staging/🟦️.ts"),"proveTrustedGisColdMapComponentV1").getText();expect(proof).toContain("cwd: sourceRoot ?? repoRoot");expect(proof).toContain("...(sourceRoot===undefined?{}:{sourceRoot})");expect(proof).not.toContain("cwd: repoRoot");
});
