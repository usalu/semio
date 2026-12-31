/** 🧩 Composes the isolated column quantity proof as a virtual donor module. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
const io=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io");
export const columnQtoDonorPath=resolve(io,"column-qto-plan.ts");
/** 🪄 Adds the guarded donor to a caller's virtual source map without changing the owner. */
export function columnQtoDonorUpdates(base:ReadonlyMap<string,string>=new Map()):Map<string,string>{
 const updates=new Map(base),sourcePath=resolve(import.meta.dirname,"ifc4-column-qto-plan.ts"),source=readFileSync(sourcePath,"utf8"),pin="19d26978a71ecec13ad957ecfe129da12388869e8cf27638bcd67e8eacb97a97";assert.equal(createHash("sha256").update(source).digest("hex"),pin);
 const unit=resolve(io,"column-length-unit.ts"),lexeme=resolve(io,"../../../../../🔎️details/✏️edit/column-depth-lexeme.ts");assert.ok(updates.has(unit)||existsSync(unit),"The parent column length proof is required");assert.ok(updates.has(lexeme)||existsSync(lexeme),"The parent column input proof is required");
 const output=source.replace(/\bfrom '([.][^']+)'/gu,(_all,specifier:string)=>{const target=specifier==='./ifc4-column-length-unit.ts'?unit:specifier==='./ifc-column-depth-lexeme.ts'?lexeme:resolve(dirname(sourcePath),specifier),path=relative(dirname(columnQtoDonorPath),target).replaceAll("\\","/");return 'from '+JSON.stringify(path.startsWith(".")?path:"./"+path)});
 if(updates.has(columnQtoDonorPath))assert.equal(updates.get(columnQtoDonorPath),output);else assert.equal(existsSync(columnQtoDonorPath),false);updates.set(columnQtoDonorPath,output);return updates;
}
