import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const root=dirname(fileURLToPath(import.meta.url));let f=await Bun.file(join(root,"pack-skip-law.json")).json();if(f.bytes!==1048576||f.fill!==165||f.firstField!==5||f.secondField!==6||f.secondValue!==42)throw Error("bad neutral fixture");let child=Bun.spawn(["repo","tools","exec","--light","python","--",join(root,"test-pack-document-skip.py")],{env:{...process.env,PACK_DOCUMENT_BYTES:String(f.bytes/4)},stdout:"inherit",stderr:"inherit"});process.exit(await child.exited);
