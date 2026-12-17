import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import equal from "lodash/isEqual.js";
const root=dirname(fileURLToPath(import.meta.url));let f=await Bun.file(join(root,"history-edit-op-law.json")).json();const sequence=f.forward.map((v,i)=>`F${i}:${v}`).concat(f.inverse.map((v,i)=>`I${i}:${v}`));if(!equal(sequence,["F0:1","F1:2","I0:3"]))throw Error("history oracle");let child=Bun.spawn(["repo","tools","exec","--light","python","--",join(root,"test-history-edit-op-visit.py")],{env:{...process.env,HISTORY_OP_LAW:sequence.join(",")},stdout:"inherit",stderr:"inherit"});process.exit(await child.exited);
