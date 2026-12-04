/** 🔏️ The generating target's cache input follows every file the render observed and every publication source. */
import {afterEach,beforeEach,expect,test} from "bun:test";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {catalogInputsDigestV1,recordingCatalogViewV1} from "../../🧾️catalog-receipt/🟦️.ts";
import type {RegistryCatalogInputView} from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";

let root="";
const contribution="🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json",descriptor="🌎️hub/🧩️compositions/🗄️stdio/🛂️.descriptor.semio",source="✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json";
const view=():RegistryCatalogInputView=>({
 kind:path=>{try{const stat=lstatSync(join(root,path));return stat.isDirectory()?"directory":"file";}catch{return null;}},
 entries:path=>readdirSync(join(root,path),{withFileTypes:true}).map(entry=>({name:entry.name,nodeKind:entry.isDirectory()?"directory" as const:"file" as const})),
 readText:path=>readFileSync(join(root,path),"utf8"),
 readBytes:path=>readFileSync(join(root,path)),
});
const write=(path:string,text:string)=>{mkdirSync(join(root,path.slice(0,path.lastIndexOf("/"))),{recursive:true});writeFileSync(join(root,path),text);};
const observed=()=>{const recording=recordingCatalogViewV1(view(),root);for(const path of [contribution,descriptor])recording.view.readText(path);recording.view.entries("🌎️hub/🧩️compositions/🗄️stdio");return recording.observations();};
const digest=(observations=observed())=>catalogInputsDigestV1(root,observations,view(),[source]);

beforeEach(()=>{root=mkdtempSync(join(tmpdir(),"catalog-inputs-"));write(contribution,'{"id":"stdio-text"}');write(descriptor,"descriptor-1");write(source,'{"contributions":[]}');});
afterEach(()=>rmSync(root,{recursive:true,force:true}));

test("the digest is stable for unchanged inputs and is a sha256",()=>{expect(digest()).toMatch(/^[0-9a-f]{64}$/u);expect(digest()).toBe(digest());});
test("changing a contribution file changes the input hash",()=>{const observations=observed(),before=digest(observations);write(contribution,'{"id":"stdio-text","enum":"StdioTextApps"}');expect(digest(observations)).not.toBe(before);});
test("changing a descriptor changes the input hash",()=>{const observations=observed(),before=digest(observations);write(descriptor,"descriptor-2");expect(digest(observations)).not.toBe(before);});
test("changing a publication source changes the input hash",()=>{const observations=observed(),before=digest(observations);write(source,'{"contributions":[{"ownerRoot":"🌎️hub"}]}');expect(digest(observations)).not.toBe(before);});
test("adding a plugin beside an observed directory changes the input hash",()=>{const observations=observed(),before=digest(observations);write("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🔣️.json","{}");expect(digest(observations)).not.toBe(before);});
test("a removed observed file changes the input hash",()=>{const observations=observed(),before=digest(observations);rmSync(join(root,descriptor));expect(digest(observations)).not.toBe(before);});
