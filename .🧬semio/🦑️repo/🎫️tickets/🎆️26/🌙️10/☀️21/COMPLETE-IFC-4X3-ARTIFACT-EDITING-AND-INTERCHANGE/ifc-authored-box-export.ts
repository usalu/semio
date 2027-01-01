/** 📦 Exports the exact pinned generated box for external test-only validation. */
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {makeAuthoredBox} from "./ifc-authored-box.ts";
const source=await makeAuthoredBox(),digest=createHash("sha256").update(source).digest("hex");
if(digest!=="604b49e99f03197f302f519f0a61d921d9687500d1d6c56f78c982372ce0159e")throw Error("box.digest");
const path=resolve(import.meta.dirname,"🗑️generated/ifc-authored-box.ifc");await Bun.write(path,source);console.log(JSON.stringify({path,sha256:digest,bytes:Buffer.byteLength(source)}));
