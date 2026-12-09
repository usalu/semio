import {landReadLiveBytesV1} from "../🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 📖️ The bytes of a live file as `readFileSync` would answer them, read by descriptor so a landing run from the sealed implementation image sees the file as it is now and not as the image captured it; throws `ENOENT` for a missing file, so the callers keep their `try`. */
export function landLiveBytesV1(path:string):Uint8Array{
 const bytes=landReadLiveBytesV1(path);
 if(bytes===null)throw Object.assign(refuseBuildV1("failed","land.enoent-no-such-file-or-directory-open",{path:String(path)}),{code:"ENOENT"});
 return bytes;
}

/** 📖️ The UTF-8 text of a live file, read like {@link landLiveBytesV1}. */
export const landLiveTextV1=(path:string):string=>Buffer.from(landLiveBytesV1(path)).toString("utf8");
