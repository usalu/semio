import {expect,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {classifyRemoteCacheRequestV1,REFUSING_STATUSES_V1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py");

test("every answer of the vectors counts as the vectors say: 503, 507, 502, 504 and no answer are refusals, 400 and 500 are not counted, the status path is no cache access",()=>{
 for(const row of vectors.cases)expect({row,got:classifyRemoteCacheRequestV1(row.url,row.method,row.status)??null}).toEqual({row,got:row.expected as never});
 expect([...REFUSING_STATUSES_V1].sort((left,right)=>left-right)).toEqual([0,401,403,429,502,503,504,507]);
});

test.skipIf(!python)("the classification equals an independent Python model on the vectors and on 2000 seeded requests",()=>{
 let seed=20261206;const next=()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296;};
 const paths=["/ac/D","/cas/D","/main/ac/D","/main/cas/D","/v1/cache/H","/main/v1/cache/H","/status","/v1/slots","/main/ac/x/y","/a/b/c/ac/D","/ac","/v1/cache"],methods=["GET","HEAD","PUT","POST","DELETE"],statuses=[0,200,201,204,400,401,403,404,409,422,429,499,500,502,503,504,507];
 const cases=[...vectors.cases.map(({url,method,status})=>({url,method,status}))];
 for(let count=0;count<2000;count++)cases.push({url:"http://c.example:6094"+paths[Math.floor(next()*paths.length)]!,method:methods[Math.floor(next()*methods.length)]!,status:statuses[Math.floor(next()*statuses.length)]!});
 const answer=Bun.spawnSync([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({cases})),stdout:"pipe",stderr:"pipe"});
 expect(new TextDecoder().decode(answer.stderr)).toBe("");
 const model=JSON.parse(new TextDecoder().decode(answer.stdout)).results as never[];
 expect(cases.map(row=>classifyRemoteCacheRequestV1(row.url,row.method,row.status)??null)).toEqual(model);
});
