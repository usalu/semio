/** 📊️ Contract: `repo remote-cache status --text` words the retention numbers of the server in English and German, one line each, warns only below the policy share, says so when the server reports no numbers, and an independent python rendering from the message catalogue gives the same lines. */
import cases from "../../../📊️status/🧪️tests/🔣️cases.json" with {type:"json"};
import {expect,test} from "bun:test";
import {join} from "node:path";
import {readRemoteCachePolicyV1} from "../../../🟦️.ts";
import {remoteCacheStatusTextV1} from "../../🟦️.ts";

const GIB=1024**3,catalogue=join(import.meta.dir,"..","..","..","📖️texts","🔣️.json"),oracle=join(import.meta.dir,"🐍️.py");
const retained=(over:Record<string,unknown>={})=>({windowSeconds:86400,puts:1200,putBytes:3*GIB,present:480,presentShare:0.4,drops:{dangling:2,stale:0,age:5,budget:700},medianAgeMilliseconds:5_400_000,minimumAgeSeconds:86400,bytesPerHour:2*GIB,targetHours:48,needBytes:96*GIB,boundBytes:40*GIB,fundedHours:20,...over});
const server=(row:Record<string,unknown>|undefined,shared?:number)=>({...row===undefined?{}:{retained:row},...shared===undefined?{}:{blobs:{referencedBytes:null,boundBytes:null,evictedBytes:0,heldSharedBytes:shared,graph:{}}}}) as never;
const python=(language:string,status:unknown,warn:number):string[]=>{
 const run=Bun.spawnSync(["python3","-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({catalogue,language,status,warn})),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,run.stderr.toString()).toBe(0);return JSON.parse(run.stdout.toString());
};

test("the status words in English: puts and share still stored, drops by reason with the median age, what the budget funds, the blobs counted once, and the warning below the share",()=>{
 expect(remoteCacheStatusTextV1("en",server(retained(),6*GIB),50)).toEqual([
  "Puts of the last 24 h: 1200 (3.00 GiB), still stored: 480 (40 %).",
  "Drops by reason: dangling 2, age 5, budget 700; median age at drop: 1.5 h.",
  "The budget funds 20 h of puts (target 48 h at 2.00 GiB per hour = 96.00 GiB; bound 40.00 GiB).",
  "Blobs that the unit cache holds as well, counted once: 6.00 GiB.",
  "Warning: only 40 % of the puts of the last day are still stored (threshold 50 %): the cache forgets what it is given.",
 ]);
});

test("the status words in German with the same numbers",()=>{
 expect(remoteCacheStatusTextV1("de",server(retained(),6*GIB),50)).toEqual([
  "Puts der letzten 24 h: 1200 (3.00 GiB), noch gespeichert: 480 (40 %).",
  "Abwürfe nach Grund: dangling 2, age 5, budget 700; mittleres Alter beim Abwurf: 1.5 h.",
  "Das Budget finanziert 20 h an Puts (Ziel 48 h bei 2.00 GiB pro Stunde = 96.00 GiB; Grenze 40.00 GiB).",
  "Blobs, die der Unit-Cache ebenfalls hält, einmal gezählt: 6.00 GiB.",
  "Warnung: nur 40 % der Puts des letzten Tages sind noch gespeichert (Schwelle 50 %): der Cache vergisst, was man ihm gibt.",
 ]);
});

test("the warning appears only strictly below the threshold, a server without numbers or without puts says so, and the default threshold is the one of the policy",()=>{
 const warns=(share:number,warn?:number)=>remoteCacheStatusTextV1("en",server(retained({presentShare:share,present:Math.round(1200*share)})),...warn===undefined?[]:[warn]).some(line=>line.startsWith("Warning"));
 expect(warns(0.499,50)).toBe(true);expect(warns(0.5,50)).toBe(false);expect(warns(1,50)).toBe(false);
 const policy=readRemoteCachePolicyV1().server.retention.warnBelowPercent;
 expect(warns(policy/100-0.01)).toBe(true);expect(warns(policy/100)).toBe(false);
 expect(remoteCacheStatusTextV1("en",server(undefined),50)).toEqual(["The server reports no retention numbers yet."]);
 expect(remoteCacheStatusTextV1("de",null,50)).toEqual(["Der Server meldet noch keine Aufbewahrungszahlen."]);
 const none=remoteCacheStatusTextV1("en",server(retained({puts:0,putBytes:0,present:0,presentShare:null,drops:{dangling:0,stale:0,age:0,budget:0},medianAgeMilliseconds:null,fundedHours:null,boundBytes:null,bytesPerHour:0,needBytes:0})),50);
 expect(none).toEqual(["Puts of the last 24 h: 0 (0 B), still stored: 0 (- %).","Drops by reason: none; median age at drop: -.","The budget funds - h of puts (target 48 h at 0 B per hour = 0 B; bound -)."]);
});

test("an independent python rendering from the message catalogue gives the same lines in both languages for varied numbers",()=>{
 const rows=[retained(),retained({presentShare:0.314,present:377,puts:1201,medianAgeMilliseconds:123_456_789,fundedHours:2.46,boundBytes:1536,bytesPerHour:1024*1024*5,needBytes:5*1024**4}),retained({presentShare:1,present:1200,drops:{dangling:0,stale:0,age:0,budget:0}}),retained({presentShare:null,medianAgeMilliseconds:null,fundedHours:null,boundBytes:null})];
 for(const row of rows)for(const shared of [undefined,0,5*GIB+GIB/4])for(const language of ["en","de"] as const)for(const warn of [50,20]){
  const status=server(row,shared);
  expect(remoteCacheStatusTextV1(language,status,warn),JSON.stringify({row,shared,language,warn})).toEqual(python(language,status,warn));
 }
 expect(remoteCacheStatusTextV1("en",server(undefined),50)).toEqual(python("en",{},50));
});

test("a budget that funds fewer hours than the minimum age says so in both languages and only then",()=>{
 const unfunded=server(retained({fundedHours:14,fundedBelowMinimum:true})),funded=server(retained({fundedHours:30,fundedBelowMinimum:false}));
 expect(remoteCacheStatusTextV1("en",unfunded,0).at(-1)).toBe("Warning: the budget funds only 14 h of puts, below the minimum age of 24 h: the oldest entries below the minimum age are evicted and writes are still accepted.");
 expect(remoteCacheStatusTextV1("de",unfunded,0).at(-1)).toBe("Warnung: das Budget finanziert nur 14 h an Puts, weniger als das Mindestalter von 24 h: die ältesten Einträge unter dem Mindestalter werden verdrängt und Schreibvorgänge weiter angenommen.");
 expect(remoteCacheStatusTextV1("en",funded,0).join("\n")).not.toContain("minimum age");
});

test("capacity is shown independently of retention for each measured reserve margin",()=>{
 for(const row of cases.casMargins)for(const language of ["en","de"] as const){
  const status={casCapacity:{sampledAtMs:1000,freeBytes:row.free,reserveBytes:row.reserve}};
  const lines=remoteCacheStatusTextV1(language,status as never,50);
  expect(lines).toContain(row[language]);expect(lines).toEqual(python(language,status,50));
 }
});
