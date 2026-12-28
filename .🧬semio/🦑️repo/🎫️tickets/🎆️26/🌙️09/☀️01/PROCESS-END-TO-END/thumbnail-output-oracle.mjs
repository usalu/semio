import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import ts from 'typescript';
import Ajv from 'ajv';
const file="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🖼️thumbnail/🟦️.ts", fixtures=JSON.parse(readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧫️fixtures/🖼️thumbnail/🔣️.json",'utf8'));
const tree=ts.createSourceFile(file,readFileSync(file,'utf8'),ts.ScriptTarget.Latest,true);
const fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='pictureOutputV1');
assert.ok(fn,'pictureOutputV1 must be exported');
const src=fn.getText(tree).replace(/^export /,'');
const js=ts.transpileModule(src,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const output=Function(js+';return pictureOutputV1;')();
const validate=new Ajv().compile({type:'object',properties:{output:{anyOf:[{type:'null'},{type:'object',required:['port','mediaType'],properties:{port:{type:'string'},mediaType:{enum:['image/png','image/svg+xml']}}}]}},required:['output']});
for(const row of fixtures.ports){assert.ok(validate(row));assert.deepEqual(output({io:{ports:row.ports}}),row.output)}
console.log('thumbnail output ports match neutral cases and Ajv');
