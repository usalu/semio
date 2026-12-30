const fs = require("node:fs");
const path = require("node:path");
const zlib = require("node:zlib");
const assert = require("node:assert/strict");
const { createHash } = require("node:crypto");
const { Readable } = require("node:stream");

const sectionNames = ["custom", "type", "import", "function", "table", "memory", "global", "export", "start", "element", "code", "data", "data-count", "tag"];

async function inspect(input) {
    const iterator = input[Symbol.asyncIterator]();
    let chunk = Buffer.alloc(0), cursor = 0, offset = 0;
    async function read(count, take = false) {
        const chosen = take ? Buffer.alloc(count) : null;
        let taken = 0;
        while (taken < count) {
            if (cursor === chunk.length) {
                const next = await iterator.next();
                if (next.done) throw Error("Truncated Wasm at byte "+offset);
                chunk = next.value;
                cursor = 0;
            }
            const n = Math.min(count-taken, chunk.length-cursor);
            if (take) chunk.copy(chosen, taken, cursor, cursor+n);
            cursor += n;
            offset += n;
            taken += n;
        }
        return chosen;
    }
    async function byteOrEnd() {
        while (cursor === chunk.length) {
            const next = await iterator.next();
            if (next.done) return null;
            chunk = next.value;
            cursor = 0;
        }
        offset++;
        return chunk[cursor++];
    }
    async function u32() {
        let value = 0;
        for (let power=0; power<=28; power+=7) {
            const byte = await byteOrEnd();
            if (byte === null) throw Error("Truncated Wasm integer");
            if (power===28 && byte>15) throw Error("Wasm integer exceeds u32");
            value += (byte&127) * 2**power;
            if (byte<128) return value;
        }
        throw Error("Invalid Wasm integer");
    }
    assert.equal((await read(8,true)).toString("hex"),"0061736d01000000","expected a core Wasm module");
    const sections = [];
    let codeBodies;
    for (let id=await byteOrEnd(); id!==null; id=await byteOrEnd()) {
        const length = await u32(), start = offset;
        let name = sectionNames[id] ?? "unknown";
        if (id===0) {
            const nameLength = await u32();
            if (nameLength>4096 || nameLength>length-(offset-start)) throw Error("Invalid Wasm custom section name length");
            name = new TextDecoder("utf-8",{fatal:true}).decode(await read(nameLength,true));
        }
        if (id===10) {
            const count = await u32(), bands=[128,1024,8192,65536,Infinity];
            if (count>length-(offset-start))throw Error("Wasm body count exceeds code section");
            const buckets=bands.map(below=>({below:Number.isFinite(below)?below:null,count:0,bytes:0}));
            let longest=0,bodyBytes=0;
            for(let at=0;at<count;at++){
                const size=await u32();
                if(size>length-(offset-start))throw Error("Wasm body exceeds code section");
                const bucket=buckets[bands.findIndex(boundary=>size<boundary)];
                bucket.count++;bucket.bytes+=size;bodyBytes+=size;longest=Math.max(longest,size);
                await read(size);
            }
            if(offset!==start+length)throw Error("Wasm code section has trailing bytes");
            codeBodies={count,bodyBytes,longest,buckets};
        } else await read(length-(offset-start));
        sections.push({id,name,bytes:length});
    }
    return {decodedBytes:offset,sections,...(codeBodies?{codeBodies}:{})};
}

async function main() {
    const folder = process.argv[2];
    if (!folder) throw Error("Usage: proof-wasm-sections.cjs <installed plugin module folder>");
    const probe = Buffer.from("0061736d0100000000030178ff010100","hex");
    assert.deepEqual(await inspect(Readable.from([probe.subarray(0,11),probe.subarray(11)])),
        {decodedBytes:probe.length,sections:[{id:0,name:"x",bytes:3},{id:1,name:"type",bytes:1}]});
    await assert.rejects(inspect(Readable.from([probe.subarray(0,-1)])), /Truncated Wasm/);
    const twoBodies=Buffer.from("0061736d010000000a080202000b0300010b","hex");
    const structure=await inspect(Readable.from([twoBodies.subarray(0,13),twoBodies.subarray(13)]));
    assert.equal(structure.codeBodies.count,2);
    assert.equal(structure.codeBodies.bodyBytes,5);
    assert.equal(structure.codeBodies.longest,3);
    assert.deepEqual(structure.codeBodies.buckets[0],{below:128,count:2,bytes:5});
    const files = fs.readdirSync(folder).filter(name=>name.endsWith(".core.wasm.gz.bin")||/\.core\d+\.wasm\.gz\.bin$/.test(name)).sort();
    assert(files.length>0,"no core Wasm gzip assets");
    for (const file of files) {
        const source = fs.createReadStream(path.join(folder,file));
        const sha256 = createHash("sha256");
        let compressedBytes=0;
        source.on("data", bytes=>{sha256.update(bytes);compressedBytes+=bytes.length;});
        const receipt = await inspect(source.pipe(zlib.createGunzip()));
        console.log(JSON.stringify({file,compressedBytes,sha256:sha256.digest("hex"),...receipt}));
    }
}

main().catch(error=>{console.error(error);process.exitCode=1;});
