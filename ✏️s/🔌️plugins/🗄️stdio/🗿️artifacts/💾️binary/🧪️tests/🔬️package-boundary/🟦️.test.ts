import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {existsSync,readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};

test("binary editor and mutation packages keep one authored owner",()=>{
 const schema={type:"object",required:["version","packages","editorDependency","routes"],properties:{version:{const:1},packages:{type:"array",minItems:2,items:{type:"object",required:["name","editor","mutation"],properties:{name:{type:"string"},editor:{type:"boolean"},mutation:{type:"boolean"}},additionalProperties:false}},editorDependency:{type:"string"},routes:{type:"array",items:{type:"string"}}},additionalProperties:false};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const root=fileURLToPath(new URL("../../",import.meta.url)),base="🏅️standards/🔖️raw/🪆️subsets/✳️any/",paths=[base+"🧬️schema/🧬️mutations/📦️packages/🦀️rust",base+"✏️editor/📦️packages/🦀️rust"],db=new Database(":memory:");
 try{db.exec("CREATE TABLE owners(name TEXT PRIMARY KEY,editor INTEGER,mutation INTEGER)");for(const [index,path] of paths.entries()){const manifest=Bun.TOML.parse(readFileSync(join(root,path,"Cargo.toml"),"utf8")) as any,source=readFileSync(join(root,path,"🦀️.rs"),"utf8");db.query("INSERT INTO owners VALUES(?,?,?)").run(manifest.package.name,Number(source.includes("pub mod editor")),Number(source.includes("pub mod mutations")));if(index===1){expect(manifest.dependencies[fixture.editorDependency]).toBeDefined();expect(manifest.lib.path).toBe("🦀️.rs");for(const group of [manifest.dependencies,manifest["dev-dependencies"]])for(const entry of Object.values(group) as any[])if(entry.path)expect(existsSync(join(root,path,entry.path))).toBe(true);expect(source).toContain("../../🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs");expect(existsSync(join(root,path,"../../../🧪️tests/🧫️fixtures/✂️hex-splices/🔣️.json"))).toBe(true);}}for(const row of fixture.packages)expect(db.query("SELECT editor,mutation FROM owners WHERE name=?").get(row.name)).toEqual({editor:Number(row.editor),mutation:Number(row.mutation)});const router=readFileSync(join(root,"📦️packages/🦀️rust/📜️script.ts"),"utf8");for(const name of fixture.routes)expect(router).toContain(name);}finally{db.close();}
});
