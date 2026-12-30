import {expect,test} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-zip-identity-cases.json";
import schema from "./ifc-zip-identity.schema.json";
import {applyZipIdentity,applyZipIdentityApp} from "./ifc-zip-identity-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),zip=resolve(root,"ifc-zip.ts"),dir=resolve(process.env.IFC_ZIP_IDENTITY_CAPTURE_DIR??resolve(import.meta.dirname,"🗑️generated/ifc-zip-identity"));
test("source and independently produced ZIP identities",async()=>{
 const validate=new Ajv({strict:true}).compile(schema);expect(validate(cases)).toBe(true);expect(validate({...cases,unexpected:true})).toBe(false);
 const zipSource=applyZipIdentity(await readFile(zip,"utf8")),app=applyZipIdentityApp(await readFile(resolve(root,"app.ts"),"utf8"));expect(app).toContain("writeIfcZip(file, ifcZipMemberName(current.filename, filename), control)");
 const build=await Bun.build({entrypoints:[zip],target:"bun",format:"esm",write:false,plugins:[{name:"zip-identity",setup(builder){builder.onLoad({filter:/ifc-zip[.]ts$/},args=>resolve(args.path)===zip?{contents:zipSource,loader:"ts",resolveDir:dirname(zip)}:undefined);}}]});if(!build.success)throw Error(build.logs.join("\n"));
 const modulePath=resolve(dir,"zip-identity-module.mjs");await Bun.write(modulePath,build.outputs[0]!);const api=await import(modulePath);
 for(const row of cases.cases){const archive=new Blob([await readFile(resolve(dir,row.id+".ifczip"))]);if(row.expected==="refuse"){await expect(api.openIfcZip(archive)).rejects.toThrow();continue;}const opened=await api.openIfcZip(archive);expect(opened.name).toBe(row.name);const output=await api.writeIfcZip(opened.source,api.ifcZipMemberName(opened.name,"model.ifc"));await writeFile(resolve(dir,row.id+"-export.ifczip"),new Uint8Array(await output.arrayBuffer()));}
 expect(api.ifcZipMemberName("nested/model.ifc","model.ifc")).toBe("model.ifc");expect(api.ifcZipMemberName("\ufeffmodel.ifc","model.ifc")).toBe("model.ifc");
},30000);
