/** 🪦️ Works out, with the repo's own sync and without writing to live, the registry of build owners after the rows without a manifest are settled; the new text goes to the file given as first argument. Run from the checkout root. */
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,join} from "node:path";
const root=process.cwd(),graph=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/",file="📋️build-owners.json";
const sync=await import(graph+"🧾️registry-consistency/🟦️.ts"),admission=await import(graph+"🚪️admission/🟦️.ts");
const text=readFileSync(join(root,file),"utf8"),registry=admission.readBuildOwnerRegistryTextV1(text),sha=(value:string)=>createHash("sha256").update(value).digest("hex");
const absent=registry.owners.filter((owner:any)=>!existsSync(join(root,owner.manifest))).map((owner:any)=>owner.root as string);
const homes=process.argv.slice(3),scope=[...absent,...homes];
const result=sync.syncOwnerRegistry(registry,sync.readOwnerTree(root,sync.OWNER_TREE_POLICY,scope),sync.OWNER_TREE_POLICY,scope);
const {registry:next,...told}=result,out=JSON.stringify(next,null,2)+"\n";
console.log(JSON.stringify({absent,...told},null,1));
console.log("canonical text of live:",JSON.stringify(registry,null,2)+"\n"===text,"base",sha(text),"new",sha(out));
const read=admission.readBuildOwnerRegistryTextV1(out);
console.log("reader accepts:",read.owners.length,"of",registry.owners.length,"rows; still without a manifest:",read.owners.filter((owner:any)=>!existsSync(join(root,owner.manifest))).length);
mkdirSync(dirname(process.argv[2]!),{recursive:true});writeFileSync(process.argv[2]!,out);
