import {test,expect} from 'bun:test';
import {readFile,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import Ajv from 'ajv';
import Parser from 'web-tree-sitter';
import review from './bim-outline-cursor-candidate-review.json';
const gen=join(import.meta.dir,'🗑️generated'),object=join(gen,'outline-cursor-objects'),root=process.cwd();
const base=JSON.parse(await readFile(join(gen,'am/01/stage.json'),'utf8'));
const pick=(suffix:string)=>{const rows=review.changes.filter(x=>x.path.endsWith(suffix));expect(rows).toHaveLength(1);return rows[0]!};
const bytes=async (suffix:string)=>await readFile(join(object,pick(suffix).after));
test('review pins the candidate preimages and each isolated postimage',async()=>{
 expect(review.changes).toHaveLength(13);
 for(const row of review.changes){expect(base.objects[row.path]??null).toBe(row.before);expect(Bun.SHA256.hash(await readFile(join(object,row.after)),'hex')).toBe(row.after);}
 await Parser.init({locateFile:()=>join(root,'node_modules/web-tree-sitter/tree-sitter.wasm')});
 const parser=new Parser();parser.setLanguage(await Parser.Language.load(join(root,'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
 for(const row of review.changes.filter(x=>x.path.endsWith('.rs'))){const source=await readFile(join(object,row.after),'utf8');expect(parser.parse(source).rootNode.hasError()).toBe(false);}
 const transient=(await bytes('🫧️transient/🦀️.rs')).toString();
 expect(transient).toContain('self.preview.probe != before.preview.probe');expect(transient).toContain('self.preview.underlay.clone_from(&base.preview.underlay)');
});
test('the exact typed decoder and independent JSON schema agree on cursor values',async()=>{
 const schema=JSON.parse((await bytes('🫧️transient/🧬️schema/🔣️.json')).toString()), validate=new Ajv().compile(schema);
 const modulePath=join(gen,'outline-cursor-contract.ts');await writeFile(modulePath,await bytes('🫧️transient/🧬️schema/🟦️.ts'));
 const {parseBimWindowTransient}=await import(pathToFileURL(modulePath).href);
 const valid={engagementInput:'',pointerGeneration:0,preview:{marks:[],running:false},gesture:{utility:'',stage:0},enteredGroup:'',stepGeneration:0,entryGeneration:0,outlineAnchor:'plan:r7',outlineOffset:64,outlineGeneration:1};
 const cases=[{value:valid,valid:true},{value:{...valid,outlineOffset:-1},valid:false},{value:{...valid,outlineOffset:1.5},valid:false},{value:{...valid,outlineOffset:9007199254740992},valid:false},{value:{...valid,outlineGeneration:-1},valid:false},{value:{...valid,outlineAnchor:7},valid:false},{value:Object.fromEntries(Object.entries(valid).filter(([key])=>key!=='outlineAnchor')),valid:false}];
 for(const row of cases){expect(!!validate(row.value)).toBe(row.valid);let passed=true;try{parseBimWindowTransient(row.value)}catch{passed=false}expect(passed).toBe(row.valid);}
});
