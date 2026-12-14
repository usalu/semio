import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {linkSync,lstatSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import fixtures from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {withNativeGraphDigestV1} from "../🟦️.ts";

const worker=process.env.SEMIO_GRAPH_VERIFY_EXECUTABLE;
const ajv=new Ajv({strict:false});
const validate=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Response"});
const request=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Read"});

test.skipIf(!worker)("physical digest, absence, stale identity and refusal agree with the shared fixture",async()=>{
    const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"gv-"));
    const signal=new AbortController().signal;
    try {
        expect(await withNativeGraphDigestV1(root,signal,async read=>{
            for(const row of fixtures.cases){
                if(row.stamp==="symlink-parent"&&process.platform==="win32")continue;
                let stamp:string|null=null;
                const file=join(root,row.path);
                if(row.payload!==undefined){
                    if(row.stamp==="symlink-parent"){
                        const other=join(root,"outside");
                        mkdirSync(other,{recursive:true});
                        writeFileSync(join(other,"leaf.json"),row.payload);
                        mkdirSync(dirname(dirname(file)),{recursive:true});
                        symlinkSync(other,dirname(file),"dir");
                    } else {
                        mkdirSync(dirname(file),{recursive:true});
                        writeFileSync(file,row.payload);
                    }
                    if(row.stamp==="hardlink")linkSync(file,join(root,"extra-link"));
                    const stat=lstatSync(file,{bigint:true});
                    if(row.stamp!==null)stamp=[stat.ino+(row.stamp==="wrong-index"?1n:0n),stat.size+(row.stamp==="wrong-size"?1n:0n),stat.mtimeNs].join(":");
                }else if(row.stamp==="absent"){stamp="1:0:1";}
                expect(request({path:row.path,stamp})).toBe(true);
                const result=await read(row.path,stamp);
                expect(validate(result),JSON.stringify(validate.errors)).toBe(true);
                expect(result.status,row.name).toBe((row.status) as never);
                if(result.status==="hashed"){
                    expect(result.digest).toBe((row.digest) as never);
                    expect(result.digest).toBe(createHash("sha256").update(row.payload!).digest("hex"));
                }
            }
            return true;
        },worker)).toBe(true);
    }finally{rmSync(root,{recursive:true,force:true});}
});

test.skipIf(!worker)("an already-cancelled graph owner does not open a worker",async()=>{
    const stop=new AbortController();
    stop.abort();
    await expect(withNativeGraphDigestV1("never-opened",stop.signal,async()=>true,worker)).rejects.toThrow();
});
