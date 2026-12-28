/** 🧷️ The tool sources a request runs: the identity of exactly the files the sealed implementation of the front door and of the kernels of its command carries, so two machines agree when they would run the same tool, whatever else differs in their trees. An edit outside those files (nearly every test, every document) keeps the identity.
 * @see ../../../../🏛️sealed/🚦️trampoline/🟦️.ts
 * @see ../🪢️pinned/🟦️.ts */
import {createHash} from "node:crypto";
import {fileURLToPath} from "node:url";
import {readSealedPointerV1,readSealedReceiptV1,sealedEntryOfV1} from "../../../../🏛️sealed/🟦️.ts";
import {trampolineKernelEntriesV1} from "../../../../🏛️sealed/🚦️trampoline/🟦️.ts";
import {repositoryCommandKernelKeyV1} from "../../../../⌨️command/🧭️selection/🟦️.ts";

/** 🏷️ The kernel entries a command runs, the front door included, and the digest of their captured sources (`ToolSources` of the schema). */
export type ToolSourcesV1=Readonly<{entries:readonly string[];sources:string}>;

const DOOR=fileURLToPath(new URL("../../../../🏛️sealed/🚪️entry/🟦️.ts",import.meta.url));

/** 🔢️ The digest of a set of captured files, each a relative path and the hash of its content: independent of order, of repetition, of the Unicode form of the names and of everything a capture remembers about one machine (its root, the times and identities of the files). Pure.
 * @see ../../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🛟️last-good/🔣️.json */
export function toolSourcesDigestV1(files:readonly (readonly string[])[]):string{
 return createHash("sha256").update([...new Set(files.map(row=>`${row[0]!.normalize("NFC")}\0${row[1]}\n`))].sort().join("")).digest("hex");
}

/** 📚️ The tool sources of the sealed entries `pointers` of the store at `root`, `undefined` when one of them has no receipt. */
export function sealedToolSourcesV1(root:string,pointers:readonly Readonly<{entry:string;digest:string}>[]):string|undefined{
 const files:(readonly string[])[]=[];
 for(const pointer of pointers){
  const tree=readSealedReceiptV1(sealedEntryOfV1(root,pointer.entry),pointer.digest)?.tree;
  if(tree===undefined||tree===null)return undefined;
  files.push(...tree.files);
 }
 return pointers.length===0?undefined:toolSourcesDigestV1(files);
}

/** 📨️ The tool sources this machine would run `argv` with (the store of the partition pin when the process runs below one), `undefined` while an entry is not sealed; it reads and runs nothing. */
export function localToolSourcesV1(root:string,argv:readonly string[],environment:Readonly<Record<string,string|undefined>>=process.env):ToolSourcesV1|undefined{
 try{
  const store=environment.SEMIO_SEALED_PARTITION_PIN?environment.SEMIO_SEALED_PARTITION_ROOT??root:root;
  const entries=[...new Set([repositoryCommandKernelKeyV1(DOOR),...trampolineKernelEntriesV1(argv,{})])].sort();
  const pointers=entries.map(entry=>readSealedPointerV1(sealedEntryOfV1(store,entry)));
  if(pointers.some(pointer=>pointer===undefined))return undefined;
  const sources=sealedToolSourcesV1(store,pointers.map(pointer=>pointer!));
  return sources===undefined?undefined:Object.freeze({entries:Object.freeze(entries),sources});
 }catch{return undefined;}
}
