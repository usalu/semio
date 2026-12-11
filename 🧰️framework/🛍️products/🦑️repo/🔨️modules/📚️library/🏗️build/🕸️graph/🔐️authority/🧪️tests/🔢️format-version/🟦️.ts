/** 🔢️ Contract: the format hash of a remembered admission moves with its schemas, its declared inferrer stamps and the explicit format version, and with no source file: an edit of the admission module (a CLI selection, a refactor) keeps every memo.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {fileURLToPath} from "node:url";
import {GRAPH_ADMISSION_FORMAT_VERSION_V1,graphAdmissionFormatHashV1,graphAdmissionFormatUrlsV1,graphAdmissionStampsV1} from "../../🟦️.ts";

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");

test("only schemas define the format files, and editing the admission module changes nothing",()=>{
 const paths=graphAdmissionFormatUrlsV1().map(url=>fileURLToPath(url));
 expect(paths.every(path=>path.endsWith(".json"))).toBe(true);
 const stamps=graphAdmissionStampsV1(),hashOf=(edited?:string)=>graphAdmissionFormatHashV1(path=>sha(path+(path===edited?"|edited":"")),stamps);
 expect(hashOf(fileURLToPath(new URL("../../../🚪️admission/🟦️.ts",import.meta.url)))).toBe(hashOf());
 expect(hashOf(paths[0])).not.toBe(hashOf());
});

test("the format version is a stamp: raising it changes the hash",()=>{
 const stamps=graphAdmissionStampsV1();
 expect(stamps).toContain("admission-format-version="+GRAPH_ADMISSION_FORMAT_VERSION_V1);
 const hash=(list:string[])=>graphAdmissionFormatHashV1(path=>sha(path),list);
 expect(hash(stamps.map(row=>row.startsWith("admission-format-version=")?"admission-format-version="+(GRAPH_ADMISSION_FORMAT_VERSION_V1+1):row))).not.toBe(hash(stamps));
});
