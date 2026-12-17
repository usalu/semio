import assert from "node:assert/strict";import {readFile} from "node:fs/promises";import {Database} from "bun:sqlite";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/",edits=[],once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};async function edit(part,fn){let path=root+part,before=await readFile(path,"utf8"),after=fn(before);assert.notEqual(before,after);edits.push([path,before,after]);}
await edit("🧪️tests/🧫️fixtures/🚦️public/🔣️.json",s=>{let doc=JSON.parse(s);assert.equal(doc.domainTables,101);delete doc.domainTables;return JSON.stringify(doc,null,2)+"\n"});
await edit("🧪️tests/🚦️public/🟦️.ts",s=>{s=once(s,',"domainTables":101','');let a=`      expect(independent.query("SELECT name FROM sqlite_schema WHERE type='table'").all().length).toBe(fixture.domainTables + fixture.metadataRows);`,b=`      const tableWidths = corpus.tableWidths as Record<string, number>;
      const names = (independent.query("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name").all() as {name:string}[]).map(row => row.name);
      expect(names).toEqual([...Object.keys(tableWidths), "semio_snapshot"].sort());
      expect(names.length).toBe(Object.keys(tableWidths).length + fixture.metadataRows);
      for (const [name, width] of Object.entries(tableWidths)) expect(independent.query("PRAGMA table_info(" + name + ")").all().length).toBe(width);`;return once(s,a,b)});
await edit("🧪️tests/🚦️public/🦀️.rs",s=>once(s,"!==c.domainTables+c.metadataRows","!==Object.keys(l.tableWidths).length+c.metadataRows"));
await edit("🧪️tests/🦀️.rs",s=>once(s,'            assert_eq!(database.tables.len(), 101);',`            let corpus = laws();
            let expected_tables = corpus["tableWidths"].as_object().expect("independent table census");
            assert_eq!(database.tables.len(), expected_tables.len());
            let actual_names: std::collections::BTreeSet<_> = database.tables.iter().map(|table| table.name.as_str()).collect();
            let expected_names: std::collections::BTreeSet<_> = expected_tables.keys().map(String::as_str).collect();
            assert_eq!(actual_names, expected_names);`));
const corpus=JSON.parse(await readFile(root+"🧪️tests/🧫️fixtures/🔣️.json","utf8")),db=new Database(":memory:");db.exec(await readFile(root+"🗄️.sql","utf8"));const names=db.query("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name").all().map(row=>row.name);assert.deepEqual(names,Object.keys(corpus.tableWidths).sort());for(const [name,width] of Object.entries(corpus.tableWidths))assert.equal(db.query("SELECT * FROM pragma_table_info(?)").all(name).length,width,name);db.close();
for(const [path,,after] of edits){if(path.endsWith('.ts'))new Bun.Transpiler({loader:'ts'}).transformSync(after);if(path.endsWith('.rs')){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString())}}assert(!Bun.argv.includes("--apply"));export const plannedEdits=edits;console.log("Archive table census staged; SQLite independently agrees with "+names.length+" names and widths.");
