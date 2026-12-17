/** 🕰️ Contract: a stat-keyed digest never serves stale content for a file that was rewritten and had its old modification time restored (replica copies, `cp -p`, `utimes`), and every Cargo invocation of the native build decides freshness by checksum instead of modification time.
 * @see https://doc.rust-lang.org/cargo/reference/unstable.html#checksum-freshness */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {digestFileV1} from "../../🟦️.ts";
import {NATIVE_BUILD_DRIVER_POLICY_V1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
let root:string;
beforeAll(()=>{root=realpathSync(mkdtempSync(join(tmpdir(),"restored-mtime-")));mkdirSync(join(root,"stamps"));});
afterAll(()=>rmSync(root,{recursive:true,force:true}));

test("a rewritten file with its old modification time restored is hashed again",()=>{
 const file=join(root,"source.rs"),stamps=join(root,"stamps");
 writeFileSync(file,"fn a(){}");const old=statSync(file),past=new Date(old.mtimeMs-86_400_000);utimesSync(file,past,past);
 expect(digestFileV1(file,stamps)).toBe(sha("fn a(){}"));
 writeFileSync(file,"fn b(){}");utimesSync(file,past,past);
 expect(statSync(file,{bigint:true}).mtimeNs).toBe(BigInt(Math.round(past.getTime()))*1000000n);
 expect(digestFileV1(file,stamps)).toBe(sha("fn b(){}"));
});

test("the native build asks Cargo for checksum freshness",()=>{expect(NATIVE_BUILD_DRIVER_POLICY_V1.checksumFreshness).toBe("true");});
