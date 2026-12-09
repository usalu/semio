/** 🪪️ Contract: a published graph receipt names its producer by the admission format hash, the generation stamp and the record stamp, never by the bytes of the graph modules; an edit of a module the admission does not define keeps the stamp (a promotion of the sealed implementation keeps every receipt), an edit of an admission module or a move of a declared stamp moves it. The stamp equals an independent Python model.
 * @see ../../🟦️.ts `graphProducerStampV1`, `graphAdmissionFormatHashV1` */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {graphAdmissionFormatHashV1,graphAdmissionFormatUrlsV1,graphAdmissionStampsV1,graphProducerStampV1,loadedGraphImplementationRowsV1,loadedGraphModuleAuthorityV1,loadedGraphProducerStampV1,buildGraphProducerAuthorityV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");

test("every vector equals the stored expectation and the independent Python model",()=>{
 for(const row of vectors.rows)expect(graphProducerStampV1(row),row.id).toBe(row.expected);
 const result=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual(vectors.rows.map(row=>row.expected));
});

test("a moved admission, generation or record stamp moves the producer, nothing else does",()=>{
 const [plain,...others]=vectors.rows.slice(0,4);
 for(const row of others)expect(row.expected,row.id).not.toBe(plain!.expected);
 expect(new Set(vectors.rows.map(row=>row.expected)).size).toBe(vectors.rows.length);
});

test("an edit of a graph module the admission does not define keeps the admission format, an edit of one it defines moves it",()=>{
 const defined=new Set(graphAdmissionFormatUrlsV1().map(url=>fileURLToPath(url))),stamps=graphAdmissionStampsV1();
 const hashOf=(edited?:string)=>graphAdmissionFormatHashV1(path=>sha(path+(path===edited?"|edited":"")),stamps);
 const other=loadedGraphImplementationRowsV1.map(row=>row.path).find(path=>!defined.has(path)),inside=[...defined][0]!;
 expect(other).toBeDefined();
 expect(hashOf(other)).toBe(hashOf());
 expect(hashOf(inside)).not.toBe(hashOf());
 expect(graphAdmissionFormatHashV1(path=>sha(path),[...stamps,"graph.extra=1"])).not.toBe(hashOf());
});

test("the loaded receipt authority is the producer stamp, not the hash of the module bytes, and a receipt of another producer is refused",()=>{
 const hash=createHash("sha256");for(const row of loadedGraphImplementationRowsV1)hash.update(row.fact.sha256);const legacy=hash.digest("hex");
 expect(loadedGraphModuleAuthorityV1.implementation).toBe(loadedGraphProducerStampV1);
 expect(loadedGraphModuleAuthorityV1.implementation).not.toBe(legacy);
 const receipt=(implementation:string)=>({version:4,module:{implementation,publication:loadedGraphModuleAuthorityV1.publication},membership:sha("m"),graph:sha("g"),observations:[]});
 expect(buildGraphProducerAuthorityV1(receipt(loadedGraphProducerStampV1),loadedGraphModuleAuthorityV1)).toBe(true);
 expect(buildGraphProducerAuthorityV1(receipt(legacy),loadedGraphModuleAuthorityV1)).toBe(false);
});
