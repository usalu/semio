import {createHash} from "node:crypto";

export function releasePacketKeyV1({source,binary,observation}){
 if(![source,binary,observation].every(value=>typeof value==="string"&&/^[a-f0-9]{64}$/u.test(value)))throw Error("Exact release source, binary and observation digests required");
 return createHash("sha256").update(JSON.stringify([1,source,binary,observation])).digest("hex");
}
