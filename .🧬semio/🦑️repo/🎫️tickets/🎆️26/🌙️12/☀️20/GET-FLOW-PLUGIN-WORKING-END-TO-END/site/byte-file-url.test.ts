import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./byte-file-url-fixture.json" with {type:"json"};
import {BYTE_FILE_URL_SCHEME,byteFileUrl,parseByteFileUrl} from "../../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

test("single byte URLs match neutral vectors and SQLite canonicality oracle",()=>{
 const db=new Database(":memory:");try{expect(BYTE_FILE_URL_SCHEME).toBe(fixture.scheme);const oracle=db.query("WITH value AS (SELECT ?1 AS url), parts AS (SELECT url,substr(url,12,64) AS root,substr(url,77,length(url)-77) AS n FROM value) SELECT CASE WHEN substr(url,1,11)=?2 AND length(url)<=8203 AND length(root)=64 AND root NOT GLOB ?5 AND substr(url,76,1)=?3 AND substr(url,-1)=?4 AND length(n)>0 AND n NOT GLOB ?6 AND substr(n,1,1)<>?7 AND CAST(CAST(n AS INTEGER) AS TEXT)=n AND CAST(n AS INTEGER) BETWEEN 1 AND ?8 THEN 1 ELSE 0 END AS valid FROM parts");for(const row of fixture.cases){const parsed=parseByteFileUrl(row.url),result=oracle.get(row.url,fixture.scheme,":","b","*[^0-9a-f]*","*[^0-9]*","0",fixture.maximumBytes) as {valid:number};expect(parsed,row.name).toEqual(row.expected);expect(Boolean(result.valid),row.name).toBe(row.expected!==null);if(parsed)expect(byteFileUrl(parsed),row.name).toBe(row.url)}}finally{db.close()}
});
