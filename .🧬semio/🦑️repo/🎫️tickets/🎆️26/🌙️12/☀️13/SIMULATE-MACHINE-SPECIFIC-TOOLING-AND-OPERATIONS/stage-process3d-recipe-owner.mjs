import assert from "node:assert/strict";import{resolve}from"node:path";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/",schema=root+"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/",snap=schema+"📸️snapshot/",model=snap+"🪚️machines-and-catalogs/🦀️.rs",records=snap+"🧱️records/📦️packages/🦀️rust/Cargo.toml",workspace=root+"Cargo.toml",lockPath=root+"Cargo.lock",source=schema+"🗣️sources/🦀️.rs",recipe=snap+"📜️recipes/🦀️.rs",rm=snap+"📜️recipes/📦️packages/🦀️rust/Cargo.toml",prefix=globalThis.process3dRecipeOwnerPrefix??new Map(),edits=[];
const read=async p=>prefix.has(p)?prefix.get(p):(await Bun.file(p).exists()?await Bun.file(p).text():null),once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)},slice=(s,a,b)=>{let i=s.indexOf(a),j=s.indexOf(b,i);assert(i>=0&&j>i,a);return s.slice(i,j)},put=async(p,a)=>{let b=await read(p);assert.notEqual(b,a,p);edits.push([p,b,a])};let old=await read(model);let kind=slice(old,"/// 🪚️ Which kernel geometry effect","/// 🌐️ One catalog-sourced text"),units=slice(old,"/// 📐️ The physical kind of a capability parameter value","/// 📍️ A quantity derived"),recipes=slice(old,"/// 🧭 Orientation of a disc","/// 🌉️ Hand `dsl::DslField` impl");assert(recipes.includes("pub enum MeasureRecipe")&&recipes.includes("impl MeasureRecipe"));let next=old;for(const p of [kind,units,recipes])next=once(next,p,"");next=once(next,'use semio_framework_value_derive::{FromValue, ToValue};','use semio_framework_value_derive::{FromValue, ToValue};\npub use p3d_recipes::{MeasureKind,ParameterUnit,DiscOrientation,MeasureRecipe};');next=once(next,'controlled_tagged_variant_field!(DiscOrientation, MeasureRecipe, RuleOperand);','controlled_tagged_variant_field!(RuleOperand);');await put(model,next);
const recipeText='//! 📜️ Flat machine capability recipe records.\nuse semio_framework_value_derive::{FromValue, ToValue};\nuse semio_s_artifact_process_process3d_document_records::{StockMaterial,ChainBarFamily,ProfileProcess};\n'+kind+units+recipes+'\ninclude!("../../../🚪️io/🪶️sqlite/📸️snapshot/🪆️native-fields/🦀️.rs");\ncontrolled_tagged_variant_field!(DiscOrientation, MeasureRecipe);\n';for(const part of [kind,units,recipes])assert(recipeText.includes(part));await put(recipe,recipeText);
let m=await read(records);m=once(m,'[dependencies]','[dependencies]\np3d-recipes = { workspace = true }');await put(records,m);const recipeManifest=`[package]
workspace = "../../../../../../../../.."
name = "p3d-recipes"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Process3D owned capability recipes"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-dsl-record = { workspace = true }
semio-framework-dsl-record-derive = { workspace = true }
semio-framework-pack-json = { workspace = true }
semio-framework-value = { workspace = true }
semio-framework-value-derive = { workspace = true }
semio-framework-value-native-owned = { workspace = true }
semio-s-artifact-process-process3d-document-records = { workspace = true }
`;await put(rm,recipeManifest);
let w=await read(workspace),member='    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧱️records/📦️packages/🦀️rust",';w=once(w,member,member+'\n    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📜️recipes/📦️packages/🦀️rust",');let anchor='[workspace.dependencies.semio-s-artifact-process-process3d-records]';w=once(w,anchor,'[workspace.dependencies.p3d-recipes]\npath = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📜️recipes/📦️packages/🦀️rust"\n\n'+anchor);await put(workspace,w);
let lock=await read(lockPath),id='name = "semio-s-artifact-process-process3d-records"',di=lock.indexOf(id),dj=lock.indexOf("\n[[package]]",di);assert(di>=0&&dj>di);let db=once(lock.slice(di,dj),'dependencies = [\n','dependencies = [\n "p3d-recipes",\n');lock=lock.slice(0,di)+db+lock.slice(dj);const deps=['semio-framework-dsl-record','semio-framework-dsl-record-derive','semio-framework-pack-json','semio-framework-value','semio-framework-value-derive','semio-framework-value-native-owned','semio-s-artifact-process-process3d-document-records'],block='[[package]]\nname = "p3d-recipes"\nversion = "0.1.0"\ndependencies = [\n'+deps.map(x=>' "'+x+'",\n').join('')+']\n\n';let entries=[...lock.matchAll(/\[\[package\]\]\nname = "([^"]+)"/g)],at=entries.find(x=>x[1]>'p3d-recipes')?.index;assert(at!==undefined&&!lock.includes('name = "p3d-recipes"'));lock=lock.slice(0,at)+block+lock.slice(at);Bun.TOML.parse(lock);await put(lockPath,lock);
let publicSrc=await read(source),inc='include_str!("../📸️snapshot/🪚️machines-and-catalogs/🦀️.rs")';publicSrc=once(publicSrc,inc,'include_str!("../📸️snapshot/📜️recipes/🦀️.rs"), '+inc);await put(source,publicSrc);
for(const[p,b,a]of edits){assert(Buffer.byteLength(resolve(p))<=256,p);if(b===null)assert(!(await Bun.file(p).exists()),p);if(p.endsWith('.rs')){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}else if(p.endsWith('Cargo.toml'))Bun.TOML.parse(a)}export const plannedEdits=edits;console.log(JSON.stringify({paths:edits.length,recipeBytes:Buffer.byteLength(recipeText),catalogueBefore:Buffer.byteLength(old),catalogueAfter:Buffer.byteLength(next),maxAbsolutePathBytes:Math.max(...edits.map(([p])=>Buffer.byteLength(resolve(p))))}));