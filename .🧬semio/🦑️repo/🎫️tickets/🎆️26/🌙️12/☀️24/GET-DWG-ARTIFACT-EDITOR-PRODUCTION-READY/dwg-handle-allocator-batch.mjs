import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import Parser from 'web-tree-sitter';
import { resolve } from 'node:path';
const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🧭️edits/';
const expected={
 '🦀️.rs':'49df4aa418a69e3ee26e06180aa76fb739a891f04beb17eb7230990218fc8664',
 '📄️layouts/🦀️.rs':'dec8ca96f94b767f6978ae222be22f5e8ee17697ae8f5a791304d556af84ce87',
 '🧱️blocks/🦀️.rs':'3f189e6ec5416ab3d064d82beeff62e985a687f4830d15a6840cb91ffcc71f31',
 '📋️clipboard/🦀️.rs':'8ae07bf48b42e924473f257918f4c1309a50d84de0e960c62780c4631b870a21',
 '🖋️create/🦀️.rs':'589c64bdd23c6bd9d70405fa7a8140091a17de2cd8717ca383659127409fb4bb',
 '🔧️modify/🦀️.rs':'9b2ab250b380d160765f60db262c6f36ae5a9fb1da7e7165b8776c0aac42cce7',
 '✂️shape/🦀️.rs':'43cee14fd25175e69b506b506861690017925cf60484607a829559ebeac0fea4',
 '📚️layers/🦀️.rs':'8f02ec29a7f964a74cfe0710eeb8093ca3ce5da158cacdeafd9abc9cad959215',
 '🧪️tests/🔬️unit/🦀️.rs':'3e4fa791c8e057a63a0034ed5fdbbbef9f8ae841914579f15f5ebdc956cd3791'
};
const sha=t=>createHash('sha256').update(t).digest('hex');
const original=new Map(), changed=new Map();
for(const [path,hash] of Object.entries(expected)){const t=await Bun.file(base+path).text();assert.equal(sha(t),hash,`${path} changed`);original.set(path,t);changed.set(path,t);}
function one(path,a,b,count=1){const t=changed.get(path);assert.equal(t.split(a).length-1,count,`${path}: expected ${count} occurrences`);changed.set(path,t.replaceAll(a,b));}
const root='🦀️.rs';
one(root,'    first_free: u64,\n    next: u64,','    next: Option<u64>,');
one(root,'        let next = header.relations.handle_seed.max(drawing.handle_seed());\n','');
one(root,'first_free: next, next, selection: Vec::new()','next: None, selection: Vec::new()');
one(root,`    pub fn allocate(&mut self) -> u64 {\n        let handle = self.next;\n        self.next += 1;\n        handle\n    }`,`    pub fn allocate(&mut self) -> Result<u64, DwgEditFault> {\n        let handle = match self.next {\n            Some(next) => next,\n            None => self.header.relations.handle_seed.max(self.drawing.objects.iter().map(|object| object.handle).max().unwrap_or_default().checked_add(1).ok_or(DwgEditFault::OutOfRange)?),\n        };\n        self.next = Some(handle.checked_add(1).ok_or(DwgEditFault::OutOfRange)?);\n        Ok(handle)\n    }`);
one(root,'pub fn adopt(&mut self, record: u64, mut object: DwgLogicalObject) -> u64 {','pub fn adopt(&mut self, record: u64, mut object: DwgLogicalObject) -> Result<u64, DwgEditFault> {');
one(root,'pub fn attach(&mut self, owner: u64, mut object: DwgLogicalObject) -> u64 {','pub fn attach(&mut self, owner: u64, mut object: DwgLogicalObject) -> Result<u64, DwgEditFault> {');
one(root,'object.handle = self.allocate();','object.handle = self.allocate()?;',2);
one(root,'        self.adopted.entry(record).or_default().push(handle);\n        handle','        self.adopted.entry(record).or_default().push(handle);\n        Ok(handle)');
one(root,'        self.put(object);\n        handle\n    }\n\n    /// 🗑️ Removes','        self.put(object);\n        Ok(handle)\n    }\n\n    /// 🗑️ Removes');
one(root,'let handle_seed = (self.next > self.first_free).then_some(self.next);','let handle_seed = self.next;');
for(const path of Object.keys(expected)){if(path===root||path.includes('tests/'))continue;const t=changed.get(path);changed.set(path,t.replaceAll('draft.allocate();','draft.allocate()?;'));}
one('📄️layouts/🦀️.rs','Some(draft.adopt(record, entity_object(34, "VIEWPORT", DwgEntityBody::Viewport(value))))','Some(draft.adopt(record, entity_object(34, "VIEWPORT", DwgEntityBody::Viewport(value)))?)');
one('📄️layouts/🦀️.rs','let viewport = draft.adopt(record, entity_object(34, "VIEWPORT", DwgEntityBody::Viewport(viewport)));','let viewport = draft.adopt(record, entity_object(34, "VIEWPORT", DwgEntityBody::Viewport(viewport)))?;');
one('📋️clipboard/🦀️.rs','draft.attach(fresh, child);','draft.attach(fresh, child)?;');
one('📋️clipboard/🦀️.rs','draft.adopt(owner, object);','draft.adopt(owner, object)?;');
one('🖋️create/🦀️.rs','let handle = draft.adopt(record, entity_object(type_code, class_name, body));','let handle = draft.adopt(record, entity_object(type_code, class_name, body))?;');
one('🖋️create/🦀️.rs','attributes.push(draft.attach(handle, entity_object(2, "ATTRIB", DwgEntityBody::Attribute(attribute))));','attributes.push(draft.attach(handle, entity_object(2, "ATTRIB", DwgEntityBody::Attribute(attribute)))?);');
one('🖋️create/🦀️.rs','let sequence_end = (!attributes.is_empty()).then(|| draft.attach(handle, entity_object(6, "SEQEND", DwgEntityBody::SequenceEnd(DwgSequenceEndEntity { common: common.clone() }))));','let sequence_end = if attributes.is_empty() { None } else { Some(draft.attach(handle, entity_object(6, "SEQEND", DwgEntityBody::SequenceEnd(DwgSequenceEndEntity { common: common.clone() })))?) };');
one('🖋️create/🦀️.rs','draft.adopt(record, object);','draft.adopt(record, object)?;');
one('🔧️modify/🦀️.rs','draft.attach(fresh, child);','draft.attach(fresh, child)?;');
one('🔧️modify/🦀️.rs','draft.adopt(record, object);','draft.adopt(record, object)?;');
one('🔧️modify/🦀️.rs','let fresh = draft.adopt(owner, entity_object(1, "TEXT", DwgEntityBody::Text(text)));','let fresh = draft.adopt(owner, entity_object(1, "TEXT", DwgEntityBody::Text(text)))?;',2);
one('🔧️modify/🦀️.rs','fn explode_path(draft: &mut Draft, owner: u64, common: &DwgEntityCommon, vertices: &[(Point, f64)], closed: bool) {','fn explode_path(draft: &mut Draft, owner: u64, common: &DwgEntityCommon, vertices: &[(Point, f64)], closed: bool) -> Result<(), DwgEditFault> {');
one('🔧️modify/🦀️.rs','let handle = draft.adopt(owner, object);\n        draft.selection.push(handle);\n    }\n}','let handle = draft.adopt(owner, object)?;\n        draft.selection.push(handle);\n    }\n    Ok(())\n}');
one('🔧️modify/🦀️.rs','explode_path(draft, owner, &common, &[(a, 0.0), (b, 0.0)], false);','explode_path(draft, owner, &common, &[(a, 0.0), (b, 0.0)], false)?;');
one('🔧️modify/🦀️.rs','explode_path(&mut draft, owner, &value.common, &vertices, value.closed);','explode_path(&mut draft, owner, &value.common, &vertices, value.closed)?;');
one('🔧️modify/🦀️.rs','explode_path(&mut draft, owner, &value.common, &vertices, value.flags & 1 != 0);','explode_path(&mut draft, owner, &value.common, &vertices, value.flags & 1 != 0)?;',2);
one('✂️shape/🦀️.rs','let handle = draft.adopt(owner, object);','let handle = draft.adopt(owner, object)?;');
const tests='🧪️tests/🔬️unit/🦀️.rs';
changed.set(tests,changed.get(tests)+`

#[test]
fn handle_allocation_vectors_are_lazy_checked_and_unpublished_on_failure() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/handle-allocator.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let read = |value: &Value| value.as_str().expect("integer string").parse::<u64>().expect("u64");
        let mut snapshot = empty();
        snapshot.header.relations.handle_seed = read(&case["header"]);
        snapshot.drawing.objects = case["objects"].as_array().expect("objects").iter().map(|value| DwgLogicalObject { handle: read(value), ..Default::default() }).collect();
        let mut draft = Draft::new(&snapshot.drawing, &snapshot.header);
        assert_eq!(draft.next, None, "{}", case["name"]);
        let mut actual = Vec::new();
        let mut fault = false;
        for _ in 0..case["count"].as_u64().expect("count") {
            match draft.allocate() { Ok(handle) => actual.push(handle), Err(DwgEditFault::OutOfRange) => { fault = true; break; }, Err(other) => panic!("unexpected: {other:?}") }
        }
        let expected: Vec<u64> = case["allocated"].as_array().expect("allocated").iter().map(read).collect();
        assert_eq!(actual, expected, "{}", case["name"]);
        assert_eq!(fault, case["fault"].as_bool().expect("fault"), "{}", case["name"]);
        if !fault {
            let edit = draft.finish().expect("finish");
            let seed = edit.mutations.iter().find_map(|mutation| match mutation { DwgMutation::EditObjects(change) => change.handle_seed, _ => None });
            let expected = case["seed"].as_str().map(|value| value.parse::<u64>().expect("seed"));
            assert_eq!(seed, expected, "{}", case["name"]);
        }
    }
}

#[test]
fn grip_move_ignores_exhausted_allocator_but_creation_refuses_without_mutation() {
    let mut snapshot = empty();
    let handle = draw(&mut snapshot, &serde_json::json!({"line": [[0.0, 0.0], [1.0, 1.0]]}));
    snapshot.header.relations.handle_seed = u64::MAX;
    let before = snapshot.clone();
    let edit = move_grip(&snapshot.drawing, &snapshot.header, handle, DwgEditGrip::Vertex(0), [2.0, 3.0]).expect("nonallocating grip");
    assert!(edit.mutations.iter().all(|mutation| match mutation { DwgMutation::EditObjects(change) => change.handle_seed.is_none(), _ => true }));
    assert!(matches!(create_line(&snapshot.drawing, &snapshot.header, DwgEditSpace::Model, [0.0, 0.0], [1.0, 1.0]), Err(DwgEditFault::OutOfRange)));
    assert_eq!(snapshot, before);
}
`);
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve('node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
for(const [path,text] of changed){const tree=parser.parse(text);assert.equal(tree.rootNode.hasError(),false,`${path}: invalid Rust syntax`);for(const line of text.split('\n'))if(/\.(allocate|adopt|attach)\(/.test(line)&&!line.includes('pub fn '))assert.ok(!/\.allocate\(\);/.test(line),`${path}: unchecked allocation`);}
if(process.argv.includes("--measure")){
 const {readRustSourceClosureV1,rustSourceCountsV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
 const root=process.cwd(),entry=resolve(base,"📦️packages/🦀️rust/🦀️.rs"),owner={manifestDirectory:resolve(base,"📦️packages/🦀️rust"),generated:()=>{}};
 for(const overlay of [false,true]){const rows=await readRustSourceClosureV1([entry],root,[],async path=>{const key=[...changed.keys()].find(p=>resolve(base,p)===path);if(overlay&&key!==undefined)return new TextEncoder().encode(changed.get(key));const f=Bun.file(path);return await f.exists()?new Uint8Array(await f.arrayBuffer()):null;},owner,undefined,false);console.log(JSON.stringify({overlay,counts:rustSourceCountsV1(rows)}));}
}
if(process.argv.includes('--audit'))for(const [path,text] of changed){for(const [i,line] of text.split('\n').entries())if(/\.(allocate|adopt|attach)\(/.test(line))console.log(path+':'+(i+1)+': '+line.trim());}
for(const [path,text] of original)assert.equal(sha(await Bun.file(base+path).text()),sha(text),`${path}: changed during preparation`);
console.log(JSON.stringify({apply:process.argv.includes('--apply'),productionLineDelta:[...changed].filter(([p])=>!p.includes('tests/')).reduce((n,[p,t])=>n+t.split('\n').length-original.get(p).split('\n').length,0),files:[...changed].map(([p,t])=>({path:p,sha256:sha(t)}))}));
if(process.argv.includes('--apply'))for(const [path,text] of changed)await Bun.write(base+path,text);
