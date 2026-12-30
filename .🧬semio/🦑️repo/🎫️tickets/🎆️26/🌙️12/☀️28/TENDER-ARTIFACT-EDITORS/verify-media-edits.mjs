import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL,fileURLToPath} from "node:url";
import {execFileSync} from "node:child_process";
const {mediaFiles,replaceMedia}=await import(pathToFileURL(resolve("formats/media.ts")));
const dir=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const root=join(dir,"media-edits");
mkdirSync(root,{recursive:true});
const load=name=>readFileSync("formats/tests/"+name);
for(const {source,target,replacement} of JSON.parse(load("media-edit.json"))){
 const [next]=await mediaFiles(new File([load(replacement)],replacement));
 const result=await replaceMedia(new File([load(source)],source),target,next.file);
 const output=join(root,source);
 writeFileSync(output,new Uint8Array(await result.arrayBuffer()));
 const schema=join(dir,source.endsWith("x83")?"gaeb-media/34/GAEB_DA_XML_83_3.4_2026-09.xsd":"onorm-media/schema_a2063_2021-03-15/onlv.xsd");
 execFileSync("xmllint",["--nonet","--noout","--schema",schema,output],{stdio:"inherit"});
}
