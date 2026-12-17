import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./hub-artifact-scheduler.json" with {type:"json"};
import {loadProductFunctionsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";

test("host producer binds its scheduler independently from the product",async()=>{
 const db=new Database(":memory:");try{for(const row of rows.cases){const {artifactSchedulerSourceV1}=await loadProductFunctionsV1(new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts",import.meta.url),["artifactSchedulerSourceV1"],{retainedCargoSchedulerRootV1:()=>row.retained??undefined,schedulerSourceRootV1:()=>"/product",snapshotOnlyLawV1:(_root:string,options:any)=>options});const result=artifactSchedulerSourceV1("/repo",{}, {},"/product",{sourceRoot:"/product"},row.host);const oracle=db.query("SELECT coalesce(?1,CASE WHEN ?2 THEN '/repo' ELSE '/product' END) AS root").get(row.retained,Number(row.host)) as {root:string};expect(result.root).toBe(oracle.root);expect(result.root).toBe(row.expected);if(row.retained)expect(result.law.sourceRoot).toBe(row.retained);}}finally{db.close();}
});
