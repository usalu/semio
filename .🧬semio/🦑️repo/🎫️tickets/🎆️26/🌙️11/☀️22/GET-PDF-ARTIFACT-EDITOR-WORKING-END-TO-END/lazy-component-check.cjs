"use strict";
const fs=require("node:fs"),path=require("node:path"),vm=require("node:vm"),assert=require("node:assert/strict"),ts=require("typescript"),Ajv=require("ajv"),{DatabaseSync}=require("node:sqlite");
const source=fs.readFileSync("🧰️framework/🔨️modules/🎠️kernel/🧩️package-components/🟦️.ts","utf8");
const js=ts.transpileModule(source,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,context={exports:{}};vm.runInNewContext(js,context);
const {readPackageComponents,packageComponentForApp}=context.exports;
const data=JSON.parse(fs.readFileSync(path.join(__dirname,"lazy-component-cases.json"),"utf8")),schema=JSON.parse(fs.readFileSync(path.join(__dirname,"lazy-component-cases.schema.json"),"utf8")),validate=new Ajv({strict:false}).compile(schema);assert.ok(validate(data));
const db=new DatabaseSync(":memory:");db.exec("create table selected(name text, value text, expected integer)");
for(const row of data.rows){let got;try{got=readPackageComponents({components:row.components},row.apps)}catch{}assert.equal(Boolean(got),row.accept,row.name);if(row.accept){assert.equal(packageComponentForApp(got,null),"base");assert.equal(packageComponentForApp(got,"vt-app"),"vt")}db.prepare("insert into selected values(?,?,?)").run(row.name,JSON.stringify(row),+row.accept)}
const sql=`select name,expected,case when exists(select 1 from json_each(selected.value,'$.components') c where json_array_length(c.value,'$.apps')=0) then 0 when exists(select value from json_each(selected.value,'$.apps') a where (select count(*) from json_each(selected.value,'$.components') c,json_each(c.value,'$.apps') ca where ca.value=a.value)<>1) then 0 when exists(select 1 from json_each(selected.value,'$.components') c,json_each(c.value,'$.apps') ca where not exists(select 1 from json_each(selected.value,'$.apps') a where a.value=ca.value)) then 0 else 1 end actual from selected`;
for(const row of db.prepare(sql).all())assert.equal(row.actual,row.expected,row.name);
console.log("actual component descriptor admission: app-less, shared and unowned refused; app partition and null selection confirmed; AJV + SQLite agree");
