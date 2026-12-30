import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { join,resolve } from "node:path";
import { loadProductFunctionsV1 } from "@semio-tech/process/testing/extracted-function";
import fixture from "./🧫️native-site-distribution-source.json";

test("release producer selection and its live Vite metadata check are anchored to the held source", async () => {
  const script=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts");
  const metadata={ownerRoot:"site",site:"site/site.json"}, declaration="site/contribution.json", sourceRoot="/frozen", workspace="/live";
  const context={catalogRoot:"/catalog",variant:"sample",workspace,profile:"release",products:"/products",inputProducts:"/products"};
  const db=new Database(":memory:");
  try {
    const oracle=db.query<{allowed:number},[string,string]>("SELECT ?1 COLLATE BINARY = ?2 AS allowed");
    for(const vector of fixture){
      const read=(path:string)=>{
        const bytes=path.startsWith(sourceRoot+"/") ? vector.frozen : vector.live;
        return Buffer.from(path.endsWith("site.json") ? JSON.stringify({ title:bytes[1] }) : bytes[0]);
      };
      const api=await loadProductFunctionsV1(script,["distributionSourceV1"],{
        join,readFileSync:read,readFile:async(path:string)=>read(path),distributionStaticSiteV1:()=>undefined,
        resolveDevContributionFile:(root:string,path:string)=>root + "/" + path,
        loadDevContribution:(root:string)=>{expect(root).toBe(sourceRoot);return metadata},
        siteEngineEnvironmentV1:(site:{title:string})=>({SITE_TITLE:site.title}),
        readBuildMode:(mode:string)=>mode,
        distributionArtifactInputsV1:(_path:string,_mode:string,environment:unknown)=>environment,
      });
      const result=api.distributionSourceV1(context,false,[{variant:"sample",devContribution:declaration}],sourceRoot);
      expect(result.artifactInputs.SITE_TITLE).toBe(vector.frozen[1]);
      expect(Boolean(oracle.get(JSON.stringify(vector.live),JSON.stringify(vector.frozen))?.allowed)).toBe(vector.admit);
      const signal=new AbortController().signal;
      if(vector.admit)await result.recheckMetadata(signal);
      else await expect(result.recheckMetadata(signal)).rejects.toThrow("Browser-site metadata differs from frozen source");
    }
  }finally{db.close()}
});
