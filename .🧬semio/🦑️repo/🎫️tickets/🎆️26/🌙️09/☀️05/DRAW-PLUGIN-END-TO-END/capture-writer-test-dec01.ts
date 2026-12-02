/** 🧾️ Retains the exact isolated Cargo test binary before its namespace retires. */
import {closeSync,copyFileSync,createReadStream,existsSync,openSync,readSync,statSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),log=join(generated,process.env.SEMIO_WRITER_CAPTURE_LOG??"writer-title-isolated-dec01.log"),destination=join(generated,process.env.SEMIO_WRITER_CAPTURE_BINARY??"draw-writer-test-dec01");let offset=existsSync(log)?statSync(log).size:0,carry="";
for(;;){
 let text="";if(existsSync(log)){const fd=openSync(log,"r");try{const bytes=Buffer.alloc(65536);for(;;){const count=readSync(fd,bytes,0,bytes.length,offset);if(!count)break;offset+=count;text+=bytes.toString("utf8",0,count);}}finally{closeSync(fd);}}
 text=carry+text;carry=text.slice(-4096);
 const found=[...text.matchAll(/Running unittests [^\n]*\(([^\n()]+)\)/g)].at(-1);
 if(found){const source=found[1]!,fd=openSync(source,"r");try{copyFileSync(source,destination);const hash=async(stream:ReturnType<typeof createReadStream>)=>{const value=createHash("sha256");for await(const chunk of stream)value.update(chunk);return value.digest("hex");};const [original,copied]=await Promise.all([hash(createReadStream(source,{fd,autoClose:false})),hash(createReadStream(destination))]);if(original!==copied)throw Error("captured executable hash differs");console.log(JSON.stringify({source,destination,bytes:statSync(destination).size,sha256:copied}));}finally{closeSync(fd);}break;}
 if(text.includes("repository:command failed")||text.includes("test result: FAILED"))throw Error("writer ended before executable capture");
 await Bun.sleep(1000);
}
