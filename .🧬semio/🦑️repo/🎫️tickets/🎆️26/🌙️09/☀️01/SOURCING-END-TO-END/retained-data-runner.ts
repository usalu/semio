import {lstatSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {readBuildOwnerRegistryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🟦️.ts";
import {retainedCatalogRootFromDataV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🗂️catalog/🟦️.ts";

export async function runCapturedBuildSourceV1(args:readonly string[]):Promise<void>{
 const root=args[0]!,owners=readBuildOwnerRegistryV1(JSON.parse(readFileSync(join(root,"📋️build-owners.json"),"utf8")));
 const kind=(path:string)=>{try{const row=lstatSync(join(root,path));return row.isFile()?"file":row.isDirectory()?"directory":"other";}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}};
 const value=retainedCatalogRootFromDataV1(owners.catalogProviders,{kind,readText:path=>readFileSync(join(root,path),"utf8")});
 if(value!=="✏️s/🧑‍💻dev/🧩️catalog/🤖️generated")throw Error("Held catalog selection differs");process.stdout.write("retained-data-ok\n");
}
