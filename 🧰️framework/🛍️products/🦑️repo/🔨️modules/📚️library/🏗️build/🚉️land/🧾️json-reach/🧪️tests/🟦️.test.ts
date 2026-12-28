import {afterEach,expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import {landMissingJsonFilesV1} from "../🟦️.ts";

const fixture=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8"));
const roots:string[]=[];
afterEach(()=>{for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});});

test("a JSON target through a linked directory is not an overlay file",()=>{
 const root=mkdtempSync(join(tmpdir(),"land-json-")),outside=mkdtempSync(join(tmpdir(),"land-json-"));roots.push(root,outside);
 mkdirSync(join(root,"src"));writeFileSync(join(outside,"data.json"),"{}");symlinkSync(outside,join(root,"src/linked"),"dir");writeFileSync(join(root,"src/reader.ts"),"import data from './linked/data.json';");
 expect(landMissingJsonFilesV1(root,["src/reader.ts"])).toEqual([{file:"src/reader.ts",specifier:"./linked/data.json",path:"src/linked/data.json"}]);
});

test("reached exact JSON targets agree with the fixture and SQLite",()=>{
 const root=mkdtempSync(join(tmpdir(),"land-json-"));roots.push(root);mkdirSync(join(root,"src"));
 writeFileSync(join(root,"src/reader.ts"),fixture.source);writeFileSync(join(root,"src/present.json"),"{}");
 writeFileSync(join(root,"src/unreached.ts"),"import './unreached.json';");
 const db=new Database(":memory:");
 const expected=db.query("select json_extract(c.value,'$.file') as file, json_extract(c.value,'$.specifier') as specifier, json_extract(c.value,'$.path') as path from json_each(?) c where not exists (select 1 from json_each(?) p where p.value=json_extract(c.value,'$.path')) order by cast(c.key as integer)").all(JSON.stringify(fixture.candidates),JSON.stringify(fixture.present));db.close();
 expect(landMissingJsonFilesV1(root,["src/reader.ts"])).toEqual(expected as ReturnType<typeof landMissingJsonFilesV1>);
 expect(landMissingJsonFilesV1(root,[])).toEqual([]);
});

test("normalizes targets and deduplicates repeated references",()=>{
 const root=mkdtempSync(join(tmpdir(),"land-json-"));roots.push(root);mkdirSync(join(root,"src"));
 writeFileSync(join(root,"src/reader.ts"),"import './sub/../gone.json'; import './sub/../gone.json'; const other = new URL(`./\\u0067one.json`, import.meta.url);");
 expect(landMissingJsonFilesV1(root,["src/reader.ts","src/reader.ts"])).toEqual([{file:"src/reader.ts",specifier:"./sub/../gone.json",path:"src/gone.json"},{file:"src/reader.ts",specifier:"./gone.json",path:"src/gone.json"}]);
});

test("URL references include only checkout-relative literals",()=>{
 const root=mkdtempSync(join(tmpdir(),"land-json-"));roots.push(root);mkdirSync(join(root,"src"));
 const source=fixture.urlCases.map((row:{url:string})=>`new URL(${JSON.stringify(row.url)}, import.meta.url);`).join("\n");
 writeFileSync(join(root,"src/reader.ts"),source);
 const expected=fixture.urlCases.filter((row:{relative:boolean})=>row.relative).map((row:{url:string})=>({file:"src/reader.ts",specifier:row.url,path:row.url.startsWith("../")?row.url.slice(3):`src/${row.url.replace(/^\.\//,"")}`}));
 expect(landMissingJsonFilesV1(root,["src/reader.ts"])).toEqual(expected);
});
