/** 🧰️ For laws about packed objects: an installation whose generation declares that it reads them, under `home`, named to the writers of this process. */
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import layout from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/📍️install-layout.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

export function declarePackedReaderV1(home:string):void{
 const generation="1".repeat(64),root=join(home,...layout.unixReceiptDirectory),folder=join(root,"g",generation);mkdirSync(folder,{recursive:true});
 writeFileSync(join(root,"current.json"),JSON.stringify({version:1,generation}));writeFileSync(join(folder,"store-formats.json"),JSON.stringify(fixture.declaration));
 process.env.SEMIO_REPO_INSTALL_HOME=home;
}
