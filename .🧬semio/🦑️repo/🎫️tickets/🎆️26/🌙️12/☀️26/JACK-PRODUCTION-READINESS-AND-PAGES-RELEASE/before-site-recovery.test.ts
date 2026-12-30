import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./before-site-recovery.cases.json";
import schema from "./before-site-recovery.schema.json";
import {admitBeforeSiteRecoveryV1,runBeforeSiteRecoveryV1} from "./before-site-recovery-core";
test("schema",()=>expect(new Ajv({strict:false}).validate(schema,cases)).toBe(true));
for(const c of cases)test(c.name,()=>{let passed=true;try{admitBeforeSiteRecoveryV1(c.old,c.lock,c.code)}catch{passed=false}const db=new Database(":memory:");const r=db.query("select ? = ? and ? = ? and ? = ? and ? = ? and ? = 0 as ok").get(c.old[0],"failed",c.old[1],"failed",c.old[2],"failed",c.lock,"finished",c.code) as any;db.close();expect(Boolean(r.ok)).toBe(c.expected);expect(passed).toBe(c.expected)});

test("ordered exact identities",async()=>{const calls:string[]=[];const x=await runBeforeSiteRecoveryV1(new AbortController().signal,{native:async()=>{calls.push("native");return "n"},publication:async n=>{calls.push(n);return "p"},site:async(n,p)=>{calls.push(n+p);return "s"}});expect(calls).toEqual(["native","n","np"]);expect(x).toEqual({native:"n",publication:"p",site:"s"})});
test("failure stops subsequent owners",async()=>{let calls=0;await expect(runBeforeSiteRecoveryV1(new AbortController().signal,{native:async()=>{throw Error("failure")},publication:async()=>{calls++;return "p"},site:async()=>{calls++;return "s"}})).rejects.toThrow("failure");expect(calls).toBe(0)});
test("cancellation between owners stops publication",async()=>{const c=new AbortController();let calls=0;await expect(runBeforeSiteRecoveryV1(c.signal,{native:async()=>{c.abort();return "n"},publication:async()=>{calls++;return "p"},site:async()=>{calls++;return "s"}})).rejects.toThrow();expect(calls).toBe(0)});

test("successor owners bind the new dispatcher cut",async()=>{const {readFile}=await import("node:fs/promises");const site=await readFile(new URL("./wait-for-native-site-successor.ts",import.meta.url),"utf8"),retry=await readFile(new URL("./retry-native-successor.ts",import.meta.url),"utf8");expect(site).toContain('script("wait-for-native-publication.ts",nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun)');expect(retry).toContain('script("wait-for-native-site-successor.ts",dispatch,targetArgument,nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun)');expect(site).not.toContain("20261229T172043198Z-23424-tuxxb7");expect(retry).not.toContain("20261229T172043198Z-23424-tuxxb7");for(const text of [site,retry])expect(new Bun.Transpiler({loader:"ts"}).transformSync(text)).toBeTruthy()});
