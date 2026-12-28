import type {DocumentAccessPortV1} from "@semio-tech/framework-renderer-react";
import {directoryAccessPermits,parseDirectoryAccessPolicyV1} from "../../../📇️directory/🛡️access-policy/🧬️schema/🟦️.ts";
import policy from "../../../📇️directory/🛡️access-policy/🔣️.json" with {type:"json"};

const directoryPolicy=parseDirectoryAccessPolicyV1(policy);
/** 🛂️ Binds the directory's document-write policy to the renderer host port. */
export const DOCUMENT_ACCESS_PORT_V1:DocumentAccessPortV1=Object.freeze({permitsDocumentWrite:(role: "author"|"spectator")=>directoryAccessPermits(directoryPolicy,[role],"document.write")});
