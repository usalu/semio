/** ⚡ Stages bounded per-query reuse of IFC type-name matching. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-type-search-work";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(app,"utf8"),before=hash(source);
assert.equal(before,"bf4ed1e5c60cfed2911a6bece311516115e68858b496471eb452948fbc345e65");
const anchor=`    const results: string[] = [];
    const candidates = previousMatches ?? current.entityOrder;
    let completed = 0;
    for (const id of candidates) {
      const declaration = current.entities.get(id)!;
      const currentName = declaration.fields.get("name")?.value;
      if (declaration.typeName.toLocaleLowerCase(language).includes(query) || currentName?.normalize("NFC").toLocaleLowerCase(language).includes(query)) results.push(id);`;
const next=`    const results: string[] = [];
    const candidates = previousMatches ?? current.entityOrder;
    const typeMatches = new Map<string, boolean>();
    let completed = 0;
    for (const id of candidates) {
      const declaration = current.entities.get(id)!;
      const type = declaration.typeName;
      let matches = typeMatches.get(type);
      if (matches === undefined) {
        matches = type.toLocaleLowerCase(language).includes(query);
        if (typeMatches.size < 2048) typeMatches.set(type, matches);
      }
      const currentName = declaration.fields.get("name")?.value;
      if (matches || currentName?.normalize("NFC").toLocaleLowerCase(language).includes(query)) results.push(id);`;
assert.equal(source.split(anchor).length,2);
const updated=source.replace(anchor,()=>next);
export const updates=new Map([[app,updated]]);
export const plan=[{file:relative(process.cwd(),app).split("\\").join("/"),before,after:hash(updated),bytes:Buffer.byteLength(updated)}];
