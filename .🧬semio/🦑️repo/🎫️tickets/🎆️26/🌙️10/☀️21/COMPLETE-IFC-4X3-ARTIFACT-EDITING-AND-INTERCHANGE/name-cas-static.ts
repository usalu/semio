import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import Parser from 'web-tree-sitter';
const editor='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor';
const file=editor+'/name-cas.rs';
await Parser.init();
const language=await Parser.Language.load(resolve('.cache/b/d/m/j/f4eb3a16090845f019ef/node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm'));
const parser=new Parser();parser.setLanguage(language);
const text=await readFile(file,'utf8'),tree=parser.parse(text),errors:unknown[]=[];
const visit=(node:any)=>{if(node.type==='ERROR'||node.isMissing())errors.push({type:node.type,start:node.startPosition});for(const child of node.namedChildren)visit(child);};
visit(tree.rootNode);assert.deepEqual(errors,[]);assert.equal(tree.rootNode.hasError(),false);
for(const anchor of ['name.original-command-required','name.stale','name.duplicate-entity','name.cancelled','original_name_worker_delegates_the_typed_edit_and_inverse','name_command_is_hidden_and_registered_for_only_its_factory'])assert.ok(text.includes(anchor),anchor);
console.log(JSON.stringify({file,nodes:tree.rootNode.namedChildCount,hasError:tree.rootNode.hasError()}));

const main=await readFile(editor+'/🦀️.rs','utf8'),mainTree=parser.parse(main);assert.equal(mainTree.rootNode.hasError(),false);for(const anchor of ['EditSelectedName { application: DslValue }','name_cas::factory::register(registry)','name_cas::factory::build(request, output, cx)','name_cas::factory::command()'])assert.ok(main.includes(anchor),anchor);console.log(JSON.stringify({file:editor+'/🦀️.rs',nodes:mainTree.rootNode.namedChildCount,hasError:mainTree.rootNode.hasError()}));

const owner=await readFile(editor+'/name-stage-owner.rs','utf8'),ownerTree=parser.parse(owner);assert.equal(ownerTree.rootNode.hasError(),false);for(const anchor of ['SourceLoan','name.stage-duplicate','name.stage-missing','original_source_scan_matches_neutral_owner_cases_and_retires'])assert.ok(owner.includes(anchor),anchor);console.log(JSON.stringify({file:editor+'/name-stage-owner.rs',nodes:ownerTree.rootNode.namedChildCount,hasError:ownerTree.rootNode.hasError()}));

for(const path of [editor+'/name-stage-body.rs','✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/🧶️guidance/type_guidance_request.rs']){const source=await readFile(path,'utf8'),parsed=parser.parse(source);assert.equal(parsed.rootNode.hasError(),false,path);console.log(JSON.stringify({file:path,nodes:parsed.rootNode.namedChildCount,hasError:parsed.rootNode.hasError()}));}
