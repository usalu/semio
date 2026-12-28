/** 🔖️ The generation a component model head names, so a launch sees a republished model without opening the store.
 * @see ../../../🧪️tests/🔭️publication-poll/🟦️.ts */
import {readFileSync} from "node:fs";
import {basename,dirname,join,resolve} from "node:path";
import {publishedCargoArtifactDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📤️published/🟦️.ts";

/** 🧭️ One component model head of the listed catalog and the generation it named when the admission read it. */
export type McpModelHeadV1=Readonly<{path:string;stamp:string}>;

/** 🔖️ The generation a model head names, empty while it is absent, `directory` for a watched folder that is there, undefined while it cannot be read. The head is a few hundred bytes replaced by an atomic rename, so no lease and no store code are needed. */
export function readMcpModelHeadStampV1(path:string):string|undefined{
 try{const generation=(JSON.parse(readFileSync(path,"utf8")) as{generation?:unknown}).generation;return typeof generation==="string"?generation:undefined;}
 catch(error){const{code}=error as NodeJS.ErrnoException;return code==="ENOENT"?"":code==="EISDIR"?"directory":undefined;}
}

/** 📍️ Where the publisher writes the executable that was admitted at `pinned` (`pinned/<owner>/<mode>/<digest>/<name>` of the compiler store): an admitted copy never changes, so only this file shows a new program. `undefined` when `pinned` has another shape. */
export function mcpPublishedExecutableV1(pinned:string,digest:string|undefined,manifest:string,mode:"prototype"|"release"):string|undefined{
 if(digest===undefined||basename(dirname(pinned))!==digest||basename(resolve(pinned,"../../../.."))!=="pinned")return;
 return join(publishedCargoArtifactDirectoryV1(resolve(pinned,"../../../../.."),manifest,mode),basename(pinned));
}
