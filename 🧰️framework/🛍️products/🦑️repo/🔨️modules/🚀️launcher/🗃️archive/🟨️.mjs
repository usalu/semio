import { inflateRawSync } from "node:zlib";

/** 📦️ Extracts only a selected executable from a digest-verified ordinary ZIP release. */
export function bunArchiveExecutable(archive, member, maximum = 256 << 20) {
    for (let at=archive.length-22; at>=Math.max(0,archive.length-65557); at--) {
        if (archive.readUInt32LE(at)!==0x06054b50 || at+22+archive.readUInt16LE(at+20)>archive.length) continue;
        const footer=at;
        let cursor=archive.readUInt32LE(at+16);
        for (let index=0; index<archive.readUInt16LE(at+10); index++) {
            if (cursor+46>footer || archive.readUInt32LE(cursor)!==0x02014b50) throw Error("Invalid Bun ZIP directory");
            const nameLength=archive.readUInt16LE(cursor+28), name=archive.subarray(cursor+46,cursor+46+nameLength).toString();
            if (name===member) {
                const flags=archive.readUInt16LE(cursor+8), method=archive.readUInt16LE(cursor+10);
                const size=archive.readUInt32LE(cursor+20), expanded=archive.readUInt32LE(cursor+24), local=archive.readUInt32LE(cursor+42);
                if (flags&1 || ![0,8].includes(method) || !expanded || expanded>maximum || local+30>cursor || archive.readUInt32LE(local)!==0x04034b50) throw Error("Invalid Bun ZIP executable");
                const start=local+30+archive.readUInt16LE(local+26)+archive.readUInt16LE(local+28);
                if (start+size>cursor) throw Error("Invalid Bun ZIP executable bound");
                const compressed=archive.subarray(start,start+size), payload=method===0?Buffer.from(compressed):inflateRawSync(compressed,{maxOutputLength:expanded});
                if (payload.length!==expanded) throw Error("Invalid Bun ZIP size");
                return payload;
            }
            cursor+=46+nameLength+archive.readUInt16LE(cursor+30)+archive.readUInt16LE(cursor+32);
        }
        break;
    }
    throw Error("Bun archive has no selected executable");
}
