import {chmodSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {deflateRawSync} from "node:zlib";
import {CAS_PACKED_POLICY_V1,casPackedPathV1} from "../🟦️.ts";

/** 🧰️ For laws about reading packed objects: the packed form of `bytes`, which no store writes any more. */
export function packedBytesV1(bytes:Uint8Array):Buffer{
 const header=Buffer.alloc(CAS_PACKED_POLICY_V1.headerBytes);header.write(CAS_PACKED_POLICY_V1.magic,"latin1");header.writeBigUInt64LE(BigInt(bytes.byteLength),4);
 return Buffer.concat([header,deflateRawSync(bytes,{level:4})]);
}

/** 🧰️ Replaces the plain object at `raw` by its packed form and answers the packed path. */
export function packStoredV1(raw:string):string{
 const packed=casPackedPathV1(raw);writeFileSync(packed,packedBytesV1(readFileSync(raw)));chmodSync(raw,0o644);rmSync(raw);return packed;
}
