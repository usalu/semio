/** 🔏 Checks oracle files against the ticket's pinned WebIFC 0.0.81 lock. */
import {createHash} from "node:crypto";
import lock from "./ifc-webifc-oracle-lock.json";

/** 📌 Rejects unknown or changed oracle assets before loading the parser. */
export function assertWebIfcIntegrityV1(name:string,bytes:Uint8Array):void {
  const expected=(lock.files as Record<string,string>)[name];
  if(!expected || createHash("sha256").update(bytes).digest("hex")!==expected) throw Error("oracle.integrity");
}
