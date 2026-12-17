import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import rows from"./🔣️route.json"with{type:"json"};
import{rootDevPlaygroundRequestV1}from"../../../🌱️birth/📨️playground-request/🟦️.ts";
import{retainedBrowserColdDigestV1}from"../🟦️.ts";
test("only an exact held prototype browser reuse request selects the cold owner",()=>{const db=new Database(":memory:");try{for(const row of rows){const request=rootDevPlaygroundRequestV1(row.argv),digest=retainedBrowserColdDigestV1(request),oracle=db.query("select ?1=1 and ?2='react' and ?3='prototype' and ?4 is not null as yes").get(Number(request?.serveExisting===true),request?.renderer??null,request?.profile??null,request?.sourceCutDigest??null)as{yes:number};expect(Boolean(digest)).toBe(row.cold);expect(Boolean(digest)).toBe(Boolean(oracle.yes));}}finally{db.close();}});
