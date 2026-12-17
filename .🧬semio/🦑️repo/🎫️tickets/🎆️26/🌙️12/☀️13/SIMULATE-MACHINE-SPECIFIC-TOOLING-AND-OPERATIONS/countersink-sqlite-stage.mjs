import { readFile, writeFile } from "node:fs/promises";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/";
const path = root + "🦀️.rs";
let rust = await readFile(path, "utf8");
const match = rust.match(/const TABLES: \[\(&str, usize\); (\d+)\] = \[([\s\S]*?)\n\];/);
if (!match) throw Error("table anchor differs");
const solidIndex = Number(match[1]), recipeIndex = solidIndex + 1;
rust = rust.replace(match[0], `const TABLES: [(&str, usize); ${solidIndex + 2}] = [${match[2]}\n    ("process3_solid_frustum", 11),\n    ("process3_recipe_countersink_cut", 6),\n];`);
function replace(before, after) {
  if (!rust.includes(before) || rust.indexOf(before) !== rust.lastIndexOf(before)) throw Error(`SQLite anchor differs: ${before}`);
  rust = rust.replace(before, after);
}
replace("        5 | 37 => &THREE,", `        5 | 37 | ${solidIndex} => &THREE,`);
replace('        MeasureRecipe::PocketCut { .. } => "pocketCut",', '        MeasureRecipe::PocketCut { .. } => "pocketCut",\n        MeasureRecipe::CountersinkCut { .. } => "countersinkCut",');
replace('        WorkingSolid::Cylinder { .. } => "cylinder",', '        WorkingSolid::Cylinder { .. } => "cylinder",\n        WorkingSolid::Frustum { .. } => "frustum",');
replace("        WorkingSolid::Sphere { radius } => {\n            put(out, 7,", `        WorkingSolid::Frustum { bottom_radius, top_radius, height } => {\n            put(out, ${solidIndex}, &[Cell::Integer(id), Cell::Real(*bottom_radius), Cell::Real(*top_radius), Cell::Real(*height)])?;\n        }\n        WorkingSolid::Sphere { radius } => {\n            put(out, 7,`);
replace("        MeasureRecipe::BoreDrill { radius, depth } => {\n            put(out, 17,", `        MeasureRecipe::CountersinkCut { bore, cutter, depth, angle } => {\n            put(out, ${recipeIndex}, &[Cell::Integer(owner), Cell::Text(bore), Cell::Text(cutter), Cell::Text(depth), Cell::Text(angle)])?;\n        }\n        MeasureRecipe::BoreDrill { radius, depth } => {\n            put(out, 17,`);
replace('        "sphere" => {\n            let row = rows.one(7, id, c)?;', `        "frustum" => {\n            let row = rows.one(${solidIndex}, id, c)?;\n            WorkingSolid::Frustum { bottom_radius: scalar(row, 2, &THREE, c)?, top_radius: scalar(row, 3, &THREE, c)?, height: scalar(row, 4, &THREE, c)? }\n        }\n        "sphere" => {\n            let row = rows.one(7, id, c)?;`);
replace('        "boreDrill" => {\n            let row = rows.one(17, parent, c)?;', `        "countersinkCut" => {\n            let row = rows.one(${recipeIndex}, parent, c)?;\n            MeasureRecipe::CountersinkCut { bore: text(row, 2, c)?, cutter: text(row, 3, c)?, depth: text(row, 4, c)?, angle: text(row, 5, c)? }\n        }\n        "boreDrill" => {\n            let row = rows.one(17, parent, c)?;`);
let sql = await readFile(root + "🗄️.sql", "utf8");
sql += '\nCREATE TABLE process3_solid_frustum (id INTEGER PRIMARY KEY, solid_id INTEGER NOT NULL REFERENCES process3_solid(id), bottom_radius REAL, top_radius REAL, height REAL, bottom_radius_ieee754_bits INTEGER NOT NULL, bottom_radius_numeric_class TEXT NOT NULL, top_radius_ieee754_bits INTEGER NOT NULL, top_radius_numeric_class TEXT NOT NULL, height_ieee754_bits INTEGER NOT NULL, height_numeric_class TEXT NOT NULL);\nCREATE TABLE process3_recipe_countersink_cut (id INTEGER PRIMARY KEY, capability_id INTEGER NOT NULL REFERENCES process3_capability(id), bore_parameter TEXT NOT NULL, cutter_parameter TEXT NOT NULL, depth_parameter TEXT NOT NULL, angle_parameter TEXT NOT NULL);\n';
const semanticPath = root + "🧮️semantic/🦀️.rs";
let semantic = await readFile(semanticPath, "utf8");
function semanticReplace(before, after) {
  if (!semantic.includes(before) || semantic.indexOf(before) !== semantic.lastIndexOf(before)) throw Error(`semantic anchor differs: ${before}`);
  semantic = semantic.replace(before, after);
}
semanticReplace('  WorkingSolid::Sphere{radius}=>', '  WorkingSolid::Frustum{bottom_radius,top_radius,height}=>{self.text("frustum")?;self.float(*bottom_radius)?;self.float(*top_radius)?;self.float(*height)?;},\n  WorkingSolid::Sphere{radius}=>');
semanticReplace('MeasureRecipe::SlotCut{width,length,depth}=>', 'MeasureRecipe::CountersinkCut{bore,cutter,depth,angle}=>s.texts([bore.as_str(),cutter.as_str(),depth.as_str(),angle.as_str()])?,MeasureRecipe::SlotCut{width,length,depth}=>');
semanticReplace('"cylinder"=>("cylinder",2),"sphere"', '"cylinder"=>("cylinder",2),"frustum"=>("frustum",3),"sphere"');
semanticReplace('"pocket-cut"=>("pocketCut",2),', '"pocket-cut"=>("pocketCut",2),"countersink-cut"=>("countersinkCut",4),');
const tsPath = root + "🟦️.ts";
let ts = await readFile(tsPath, "utf8");
const tableList = ts.match(/const tables=\[([^\]]+)\]as const;/);
const widthList = ts.match(/const widths=\[([^\]]+)\];/);
if (!tableList || !widthList || tableList[1].split(",").length !== solidIndex || widthList[1].split(",").length !== solidIndex) throw Error("TypeScript table order differs from Rust");
ts = ts.replace(tableList[0], `const tables=[${tableList[1]},"process3_solid_frustum","process3_recipe_countersink_cut"]as const;`);
ts = ts.replace(widthList[0], `const widths=[${widthList[1]},11,6];`);
function tsReplace(before, after) {
  if (!ts.includes(before) || ts.indexOf(before) !== ts.lastIndexOf(before)) throw Error(`TypeScript SQLite anchor differs: ${before}`);
  ts = ts.replace(before, after);
}
tsReplace('};\nfunction bits(v:Binary64)', `,${solidIndex}:[{index:2,width:64},{index:3,width:64},{index:4,width:64}]};\nfunction bits(v:Binary64)`);
tsReplace('case"sphere":await put(7,[id,bits(v.radius)]);', `case"frustum":await put(${solidIndex},[id,bits(v.bottomRadius),bits(v.topRadius),bits(v.height)]);break;case"sphere":await put(7,[id,bits(v.radius)]);`);
tsReplace('case"boreDrill":await put(17,[id,v.radius,v.depth]);', `case"countersinkCut":await put(${recipeIndex},[id,v.bore,v.cutter,v.depth,v.angle]);break;case"boreDrill":await put(17,[id,v.radius,v.depth]);`);
tsReplace('case"sphere":return{kind,radius:f(this.one(7,id)!,2,7)};', `case"frustum":{const r=this.one(${solidIndex},id)!;return{kind,bottomRadius:f(r,2,${solidIndex}),topRadius:f(r,3,${solidIndex}),height:f(r,4,${solidIndex})}}case"sphere":return{kind,radius:f(this.one(7,id)!,2,7)};`);
tsReplace('case"boreDrill":{const r=this.one(17,id)!;', `case"countersinkCut":{const r=this.one(${recipeIndex},id)!;return{recipe,bore:t(r,2),cutter:t(r,3),depth:t(r,4),angle:t(r,5)}}case"boreDrill":{const r=this.one(17,id)!;`);
const testPath = root + "🧪️tests/🦀️.rs";
let test = await readFile(testPath, "utf8");
function testReplace(before, after) {
  if (!test.includes(before) || test.indexOf(before) !== test.lastIndexOf(before)) throw Error(`SQLite test anchor differs: ${before}`);
  test = test.replace(before, after);
}
testReplace('        MeasureRecipe::PocketCut { diameter: literal.into(), depth: String::new() },', '        MeasureRecipe::PocketCut { diameter: literal.into(), depth: String::new() },\n        MeasureRecipe::CountersinkCut { bore: literal.into(), cutter: literal.into(), depth: literal.into(), angle: literal.into() },');
testReplace('        WorkingSolid::Cylinder { radius: f, height: f },', '        WorkingSolid::Cylinder { radius: f, height: f },\n        WorkingSolid::Frustum { bottom_radius: f, top_radius: f, height: f },');
testReplace('        WorkingSolid::Sphere { radius } => assert_eq!(radius.to_bits(), w),', '        WorkingSolid::Frustum { bottom_radius, top_radius, height } => { for f in [bottom_radius, top_radius, height] { assert_eq!(f.to_bits(), w) } }\n        WorkingSolid::Sphere { radius } => assert_eq!(radius.to_bits(), w),');
const supportPath = root + "🧪️tests/🧰️support/🟦️.ts";
let support = await readFile(supportPath, "utf8");
support = support.replace('{ recipe: "pocketCut", diameter: literal, depth: "" },', '{ recipe: "pocketCut", diameter: literal, depth: "" }, { recipe: "countersinkCut", bore: literal, cutter: literal, depth: literal, angle: literal },');
support = support.replace('{ kind: "cylinder", radius: f, height: f },', '{ kind: "cylinder", radius: f, height: f }, { kind: "frustum", bottomRadius: f, topRadius: f, height: f },');
const fixturePath = root + "🧪️tests/🧫️fixtures/🔣️.json";
const fixture = JSON.parse(await readFile(fixturePath, "utf8"));
fixture.recipeVariants.push("countersinkCut");
fixture.solidVariants.push("frustum");
fixture.tableWidths.process3_solid_frustum = 11;
fixture.tableWidths.process3_recipe_countersink_cut = 6;
await writeFile(path, rust);
await writeFile(root + "🗄️.sql", sql);
await writeFile(semanticPath, semantic);
await writeFile(tsPath, ts);
await writeFile(testPath, test);
await writeFile(supportPath, support);
await writeFile(fixturePath, JSON.stringify(fixture, null, 2) + "\n");
