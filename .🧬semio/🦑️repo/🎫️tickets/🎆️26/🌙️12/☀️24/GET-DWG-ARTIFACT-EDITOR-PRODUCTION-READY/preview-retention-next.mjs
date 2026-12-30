const base='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/';
export const changes=new Map();
function rep(s,a,b){if(s.split(a).length!==2)throw Error('anchor '+a.slice(0,120)+' count '+(s.split(a).length-1));return s.replace(a,b)}
async function edit(p,f){const s=await Bun.file(base+p).text(),n=f(s);if(n===s)throw Error('unchanged '+p);changes.set(base+p,n)}
await edit('🧬️schema/📸️snapshot/📦️objects/🗃️tables/🦀️.rs',s=>{const a='#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]\n#[canonical_json(owner = semio_framework_pack_json)]\n#[value(rename_all = "camelCase")]\npub struct DwgBlockHeaderTableRecord {';s=rep(s,a,a.replace('pub struct DwgBlockHeaderTableRecord {','pub struct DwgBlockPreview {\n    pub source_version: String,\n    pub bytes: Vec<u8>,\n}\n')+a);return rep(s,'pub struct DwgBlockHeaderTableRecord {\n    pub common: DwgTableRecordCommon,','pub struct DwgBlockHeaderTableRecord {\n    pub common: DwgTableRecordCommon,\n    #[value(default, skip_serializing_if = "Option::is_none")]\n    pub block_preview: Option<DwgBlockPreview>,')});
await edit('🧬️schema/🟦️.ts',s=>rep(s,'export interface DwgBlockHeaderTableRecord { common:DwgTableRecordCommon;','export interface DwgBlockPreview { sourceVersion:"AC1015"|"AC1018"|"AC1021";bytes:number[]; }\nexport interface DwgBlockHeaderTableRecord { common:DwgTableRecordCommon;blockPreview?:DwgBlockPreview|null;'));
await edit('🧬️schema/🔣️.json',s=>{s=rep(s,'"legacyTableFlags": {','"blockPreview": {"type":"object","properties":{"sourceVersion":{"enum":["AC1015","AC1018","AC1021"]},"bytes":{"type":"array","items":{"type":"integer","minimum":0,"maximum":255}}},"required":["sourceVersion","bytes"],"additionalProperties":false},\n    "legacyTableFlags": {');return rep(s,'"common":{"$ref":"#/definitions/tableRecordCommon"}},"required":["common"]','"common":{"$ref":"#/definitions/tableRecordCommon"},"blockPreview":{"anyOf":[{"$ref":"#/definitions/blockPreview"},{"type":"null"}]}},"required":["common"]')});
for(const prefix of ['', '📸️snapshot/', '🔺️diff/']){await edit('🧬️schema/'+prefix+'🔗️.graphql',s=>rep(s,'type DwgTableRecordValue { common: DwgTableRecordCommon! }','type DwgBlockPreview { sourceVersion: String!, bytes: [Int!]! }\ntype DwgTableRecordValue { common: DwgTableRecordCommon!, blockPreview: DwgBlockPreview }'));await edit('🧬️schema/'+prefix+'🛰️.proto',s=>rep(s,'message DwgTableRecordValue { DwgTableRecordCommon common = 1; }','message DwgBlockPreview { string source_version = 1; repeated uint32 bytes = 2; }\nmessage DwgTableRecordValue { DwgTableRecordCommon common = 1; DwgBlockPreview block_preview = 2; }'))}
await edit('🚪️io/📥️import/📦️objects/🗃️tables/🦀️.rs',s=>{
  const from=s.indexOf('    let skipped = if preview_size == 0 {');
  const to=s.indexOf('    let (insert_units, explodable, block_scaling)',from);
  if(from<0||to<from)throw Error('preview reader block');
  const before=s.slice(from,to);
  if(!before.includes('data.skip_bits(preview_bits)?;'))throw Error('bounded reader guard changed');
  const after = [
   "    let (block_preview, skipped) = if layout >= DwgObjectLayout::R2010 {",
   "        if preview_size != 0 {",
   '            return Err(format!("block header {handle:#x} has unsupported semantic preview of {preview_size} bytes"));',
   "        }",
   "        (None, None)",
   "    } else {",
   '        let end = data.bit_position().checked_add(preview_bits).ok_or("block preview size overflow")?;',
   '        let input = data.bytes.get(data.byte_pos..end.div_ceil(8)).ok_or_else(|| format!("block header {handle:#x} preview exceeds the backing data"))?;',
   "        let shift = data.bit_position() % 8;",
   "        let mut bytes = Vec::new();",
   '        bytes.try_reserve_exact(preview_size).map_err(|_| "block preview allocation failed")?;',
   "        if shift == 0 {",
   "            bytes.extend_from_slice(input);",
   "        } else {",
   "            bytes.extend(input.windows(2).map(|pair| (pair[0] << shift) | (pair[1] >> (8 - shift))));",
   "        }",
   "        data.skip_bits(preview_bits)?;",
   '        let source_version = match layout { DwgObjectLayout::R2000 => "AC1015", DwgObjectLayout::R2004 => "AC1018", DwgObjectLayout::R2007 => "AC1021", _ => unreachable!() };',
   '        let omitted = (preview_size != 0).then_some("block preview picture");',
   "        (Some(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgBlockPreview { source_version: source_version.into(), bytes }), omitted)",
   "    };",
   ""
  ].join("\n");
  return rep(rep(s,before,after),'DwgBlockHeaderTableRecord { common, anonymous,','DwgBlockHeaderTableRecord { common, block_preview, anonymous,');
});
const sqlold='layout_handle_high INTEGER CHECK(layout_handle_high BETWEEN 0 AND 4294967295), layout_handle_low INTEGER CHECK(layout_handle_low BETWEEN 0 AND 4294967295), CHECK((layout_handle_high IS NULL) = (layout_handle_low IS NULL))';
const sqlnew='layout_handle_high INTEGER CHECK(layout_handle_high BETWEEN 0 AND 4294967295), layout_handle_low INTEGER CHECK(layout_handle_low BETWEEN 0 AND 4294967295), preview_source_version TEXT, preview_bytes BLOB, CHECK((layout_handle_high IS NULL) = (layout_handle_low IS NULL)), CHECK((preview_source_version IS NULL AND preview_bytes IS NULL) OR (preview_source_version IS NOT NULL AND preview_source_version IN (\'AC1015\',\'AC1018\',\'AC1021\') AND preview_bytes IS NOT NULL AND typeof(preview_bytes)=\'blob\'))';
for(const p of ['🚪️io/🪶️sqlite/📸️snapshot/🗃️tables/🗄️.sql','🚪️io/🪶️sqlite/📸️snapshot/🗃️tables/🟦️.ts'])await edit(p,s=>rep(s,sqlold,sqlnew));
await edit('🚪️io/🪶️sqlite/📸️snapshot/🗃️tables/📇️records/🟦️.ts',s=>{s=rep(s,'...H(v.endBlockEntityHandle),...O(v.layoutHandle)],id)','...H(v.endBlockEntityHandle),...O(v.layoutHandle),v.blockPreview?.sourceVersion??null,v.blockPreview==null?null:Uint8Array.from(v.blockPreview.bytes,byte=>Number(Y(byte)))],id)');s=rep(s,'case"block_header":{const r=await reader.component("dwg_block_header_record",id);return','case"block_header":{const r=await reader.component("dwg_block_header_record",id),source=dwgOptionalText(r,20),bytes=r.value(21);if(source===undefined?bytes!==null:((source!=="AC1015"&&source!=="AC1018"&&source!=="AC1021")||!(bytes instanceof Uint8Array)))throw new Error("DWG block preview is invalid");return');return rep(s,'layoutHandle:dwgOptionalUnsigned(r,18,19)}};}','layoutHandle:dwgOptionalUnsigned(r,18,19),blockPreview:source===undefined?undefined:{sourceVersion:source as "AC1015"|"AC1018"|"AC1021",bytes:Array.from(bytes as Uint8Array)}}};}')});
await edit('🚪️io/🪶️sqlite/📸️snapshot/🗃️tables/📇️records/🦀️.rs',s=>{s=rep(s,'DwgTableRecordCommon,DwgLegacyTableFlags','DwgTableRecordCommon,DwgLegacyTableFlags,DwgBlockPreview');s=rep(s,'let layout=optional_words(v.layout_handle);\n            projection.insert_key("dwg_block_header_record"','let layout=optional_words(v.layout_handle);let preview=v.block_preview.as_ref();\n            projection.insert_key("dwg_block_header_record"');s=rep(s,'layout[0],layout[1]])?;\n            for(table,values)in [("dwg_block_header_owned_entity_handle"','layout[0],layout[1],preview.map(|v|T(&v.source_version)).unwrap_or(N),preview.map(|v|Cell::Blob(&v.bytes)).unwrap_or(N)])?;\n            for(table,values)in [("dwg_block_header_owned_entity_handle"');s=rep(s,'let r=reader.component("dwg_block_header_record",id)?;\n            let owned_entity_handles','let r=reader.component("dwg_block_header_record",id)?;\n            let block_preview=match (optional_text(r,20)?,r.value(21)?) {(None,N)=>None,(Some(source),Cell::Blob(bytes)) if matches!(source.as_str(),"AC1015"|"AC1018"|"AC1021")=>Some(DwgBlockPreview{source_version:source,bytes:bytes.to_vec()}),_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"DWG block preview is invalid"))};\n            let owned_entity_handles');return rep(s,'DwgBlockHeaderTableRecord{common,anonymous:','DwgBlockHeaderTableRecord{common,block_preview,anonymous:')});
await edit('🚪️io/🪶️sqlite/📸️snapshot/📏️encoding/🦀️.rs',s=>rep(s,'DwgTableRecordBody::BlockHeader(v)=>{b.add(6144)?;table_common(&v.common,b)?;','DwgTableRecordBody::BlockHeader(v)=>{b.add(6144)?;table_common(&v.common,b)?;if let Some(preview)=&v.block_preview{text(&preview.source_version,b)?;b.add(preview.bytes.len())?;}'));
await edit('🚪️io/📤️export/📦️objects/🗃️tables/🦀️.rs',s=>{s=rep(s,'    if let DwgTableRecordBody::BlockHeader(value) = body {\n        if value.anonymous {','    if let DwgTableRecordBody::BlockHeader(value) = body {\n        if value.block_preview.as_ref().is_some_and(|preview| !preview.bytes.is_empty()) { return Err("block preview cannot be represented in R2010".into()); }\n        if value.anonymous {');return rep(s,'    if value.common.legacy_table_flags.as_ref().is_some_and(|flags| flags.source_version != "AC1018"','    if value.block_preview.as_ref().is_some_and(|stored| stored.source_version != "AC1018" || stored.bytes.as_slice() != preview) { return Err("R2004 BLOCK_HEADER preview cannot be represented safely".into()); }\n    if value.common.legacy_table_flags.as_ref().is_some_and(|flags| flags.source_version != "AC1018"')});
await edit('🚪️io/📤️export/🧪️tests/➕️extended/🦀️.rs',s=>{s=rep(s,'    assert_eq!(decoded.body, Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(expected_block))));','    expected_block.block_preview = Some(semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgBlockPreview { source_version: "AC1018".into(), bytes: vec![] });\n    assert_eq!(decoded.body, Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(expected_block))));');s=rep(s,'        let body=object.body.unwrap();','        if index != 1 { let written=semio_s_artifact_stdio_dwg_write_objects::standards::v_ac1024::subsets::any::io::export::objects::tables::encode_r2004_block_header_frame(&object,30,false,0,&[]); assert_eq!(written.is_ok(),index==0); }\n        let body=object.body.unwrap();');s=rep(s,'        let flags=block.common.legacy_table_flags.as_ref().unwrap();','        let preview=block.block_preview.as_ref().unwrap();\n        assert_eq!(preview.source_version,"AC1018");\n        assert_eq!(preview.bytes,case["preview"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap() as u8).collect::<Vec<_>>());\n        let flags=block.common.legacy_table_flags.as_ref().unwrap();');s=rep(s,'    assert_eq!(bodies[0], bodies[2]);','    assert_ne!(bodies[0], bodies[2]);');return s});
const typePath=base+'🧬️schema/📸️snapshot/📦️objects/🗃️tables/🦀️.rs';
const typeText=changes.get(typePath);
const blockField='    #[value(default, skip_serializing_if = "Option::is_none")]\n    pub block_preview: Option<DwgBlockPreview>,\n';
const blockStart=typeText.indexOf('pub struct DwgBlockHeaderTableRecord {');
const blockEnd=typeText.indexOf('\n}',blockStart);
const blockShape=typeText.slice(blockStart,blockEnd);
changes.set(typePath,rep(typeText,blockShape,rep(blockShape,blockField,'')+'\n'+blockField.trimEnd()));
const schemaPath = base+'🧬️schema/🔣️.json';
const schemaText = changes.get(schemaPath);
const tableBodyLine = schemaText.split('\n').find(line=>line.includes('"tableRecordBody":'));
if(!tableBodyLine||!tableBodyLine.endsWith(',')||!tableBodyLine.includes('blockPreview'))throw Error('block discriminator anchor');
const tableBody = JSON.parse('{'+tableBodyLine.slice(0,-1)+'}').tableRecordBody;
tableBody.if = {properties:{kind:{const:'blockHeader'}}};
tableBody.else = {properties:{value:{not:{required:['blockPreview']}}}};
changes.set(schemaPath,rep(schemaText,tableBodyLine,'    "tableRecordBody": '+JSON.stringify(tableBody)+','));
const tableWriter=base+'🚪️io/📤️export/📦️objects/🗃️tables/🦀️.rs';
changes.set(tableWriter,rep(changes.get(tableWriter),
  '    if value.block_preview.as_ref().is_some_and(|stored| stored.source_version != "AC1018" || stored.bytes.as_slice() != preview) { return Err("R2004 BLOCK_HEADER preview cannot be represented safely".into()); }',
  ['    if value.common.legacy_table_flags.is_some() && value.block_preview.is_none() {',
   '        return Err("R2004 BLOCK_HEADER source preview is unknown".into());',
   '    }',
   '    if value.block_preview.as_ref().is_some_and(|stored| stored.source_version != "AC1018" || stored.bytes.as_slice() != preview) {',
   '        return Err("R2004 BLOCK_HEADER preview cannot be represented safely".into());',
   '    }'].join("\n")));
await edit('🚪️io/🪶️sqlite/📸️snapshot/🔢️number/🟦️.ts',s=>rep(s,
  '  async checkpoint():Promise<void>{await artifactSqliteCheckpoint(this.options,"projectSnapshot",this.rows,0);}',
  ['  async prepareOctets(values:readonly number[]):Promise<Uint8Array>{',
   '    const length=values.length;',
   '    artifactSqliteValueBudget(this.bytes+8+length,this.options);',
   '    await artifactSqliteCheckpoint(this.options,"projectSnapshot",0,length,length>=65_536);',
   '    const result=new Uint8Array(length);',
   '    for(let offset=0;offset<length;offset+=65_536){',
   '      if(offset!==0)await artifactSqliteCheckpoint(this.options,"projectSnapshot",offset,length);',
   '      const end=Math.min(offset+65_536,length);',
   '      for(let index=offset;index<end;index++){',
   '        const value=values[index];',
   '        if(value===undefined||!Number.isInteger(value)||value<0||value>255)throw new Error("DWG block preview byte is invalid");',
   '        result[index]=value;',
   '      }',
   '    }',
   '    return result;',
   '  }',
   '  async checkpoint():Promise<void>{await artifactSqliteCheckpoint(this.options,"projectSnapshot",this.rows,0);}'].join("\n")));
const projection=base+'🚪️io/🪶️sqlite/📸️snapshot/🗃️tables/📇️records/🟦️.ts';
let projectionText=changes.get(projection);
projectionText=rep(projectionText,
  'v.blockPreview==null?null:Uint8Array.from(v.blockPreview.bytes,byte=>Number(Y(byte)))',
  'v.blockPreview==null?null:await p.prepareOctets(v.blockPreview.bytes)');
projectionText=rep(projectionText,'const Y=',
  ['import {artifactSqliteCheckpoint,artifactSqliteValueBudget,type ArtifactSqliteOptions} from "@semio-tech/framework/io/sqlite-snapshot/artifact";',
   '',
   '/** 🖼️ Reconstruct preview octets under the existing snapshot value budget. */',
   'async function previewOctets(bytes:Uint8Array,options:ArtifactSqliteOptions):Promise<number[]>{',
   '  const length=bytes.byteLength;',
   '  artifactSqliteValueBudget(length*8,options);',
   '  await artifactSqliteCheckpoint(options,"reconstructSnapshot",0,length,length>=65_536);',
   '  const result=new Array<number>(length);',
   '  for(let offset=0;offset<length;offset+=65_536){',
   '    if(offset!==0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",offset,length);',
   '    const end=Math.min(offset+65_536,length);',
   '    for(let index=offset;index<end;index++)result[index]=bytes[index]!;',
   '  }',
   '  return result;',
   '}',
   '',
   'const Y='].join("\n"));
projectionText=rep(projectionText,'bytes:Array.from(bytes as Uint8Array)','bytes:await previewOctets(bytes as Uint8Array,reader.options)');
changes.set(projection,projectionText);
const extPath=base+'🚪️io/📤️export/🧪️tests/➕️extended/🦀️.rs';
const ext=changes.get(extPath);
changes.set(extPath,rep(ext,
  '    assert!(encode_r2004_block_header_frame(&decoded, 30, true, 0, &[]).is_err());',
  ['    assert!(encode_r2004_block_header_frame(&decoded, 30, true, 0, &[]).is_err());',
   '    let mut unknown = decoded.clone();',
   '    if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(value))) = &mut unknown.body {',
   '        value.block_preview = None;',
   '    }',
   '    assert_eq!(encode_r2004_block_header_frame(&unknown, 30, false, 0, &[]).unwrap_err(), "R2004 BLOCK_HEADER source preview is unknown");'].join("\n")));
const projectionTest=base+'🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/📇️records/block-preview.test.ts';
const pendingTest=await Bun.file(projectionTest+'.pending').text();
if(await Bun.file(projectionTest).exists())throw Error('preview projection test already exists');
let test=rep(pendingTest,' const p=await DwgProjection.create(DWG_SQLITE_SCHEMA);',
  ' const cases=[...fixture.cases.map(item=>item.preview),undefined];\n const p=await DwgProjection.create(DWG_SQLITE_SCHEMA);');
test=rep(test,'for(const [index,row] of fixture.cases.entries())','for(const [index,preview] of cases.entries())');
test=rep(test,'{...block,value:{...block.value,blockPreview:row.preview??undefined}} as never','{...block,value:{...block.value,...preview===undefined?{}:{blockPreview:preview}}}');
test=rep(test,'fixture.cases.map(({preview})=>','cases.map(preview=>');
test=rep(test,'fixture.cases[index]!.preview','cases[index]??null');
test=rep(test,'expect(value.value.blockPreview??null).toEqual(cases[index]??null);','expect(value.value.blockPreview??null).toEqual(cases[index]??null);');
test=rep(test,' const cases=[...fixture.cases.map(item=>item.preview),undefined];',
 [" const cases=fixture.cases.map(({preview})=>{",
  "  if(preview===null)return null;",
  "  const {sourceVersion,bytes}=preview;",
  '  if(sourceVersion!=="AC1015"&&sourceVersion!=="AC1018"&&sourceVersion!=="AC1021")throw Error("fixture preview format");',
  "  return {sourceVersion,bytes};",
  " });",
  " const inputs=[...cases,undefined];"].join('\n'));
test=rep(test,'of cases.entries())','of inputs.entries())');
test=rep(test,'toEqual(cases.map','toEqual(inputs.map');
test=rep(test,'toEqual(cases[index]','toEqual(inputs[index]');
changes.set(projectionTest,test);
await edit('🚪️io/📤️export/📦️objects/🦀️.rs',s=>{
  const active=s.indexOf('pub fn encode_r2004_object_frame');
  if(active<0)throw Error('AC1018 dispatcher anchor');
  const before=s.slice(0,active),tail=s.slice(active);
  const next=rep(tail,
    '        Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(_))) => tables::encode_r2004_layer_record_frame(object, codepage).map_err(|error| format!("{error:?}")),',
    ['        Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(header))) => {',
     '            let flags = header.common.legacy_table_flags.as_ref().filter(|value| value.source_version == "AC1018");',
     '            let preview = header.block_preview.as_ref().filter(|value| value.source_version == "AC1018");',
     '            match (flags, preview) {',
     '                (Some(flags), Some(preview)) => tables::encode_r2004_block_header_frame(object, codepage, flags.xref64, flags.xref_index_plus_one, &preview.bytes),',
     '                (None, _) => Err("source table flags are unavailable".into()),',
     '                (_, None) => Err("source block preview is unavailable".into()),',
     '            }',
     '        },',
     '        Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(_))) => tables::encode_r2004_layer_record_frame(object, codepage).map_err(|error| format!("{error:?}")),'].join("\n"));
  return before+next;
});
const testsWithPreview=changes.get(extPath);
const legacyStart=testsWithPreview.indexOf('fn r2004_block_header_reader_retains_wire_flags_and_reports_preview()');
if(legacyStart<0)throw Error('legacy preview reader tests');
const legacyHead=testsWithPreview.slice(0,legacyStart),legacyTail=testsWithPreview.slice(legacyStart);
const dispatchTests=rep(legacyTail,
  '        let body=object.body.unwrap();',
  [
   '        use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody;',
   '        use semio_s_artifact_stdio_dwg_write_objects::standards::v_ac1024::subsets::any::io::export::objects::encode_r2004_object_frame;',
   '        let names = std::collections::BTreeMap::new();',
   '        let dispatched = encode_r2004_object_frame(&object, &names, 30);',
   '        if index < 2 { assert_eq!(dispatched.unwrap(), bytes); }',
   '        else { assert!(dispatched.unwrap_err().contains("unsupported fields")); }',
   '        if index == 0 {',
   '            let mut missing = object.clone();',
   '            let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(block))) = &mut missing.body else { unreachable!() };',
   '            block.common.legacy_table_flags = None;',
   '            assert!(encode_r2004_object_frame(&missing, &names, 30).unwrap_err().contains("source table flags"));',
   '            let mut unknown = object.clone();',
   '            let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(block))) = &mut unknown.body else { unreachable!() };',
   '            block.block_preview.as_mut().unwrap().source_version = "AC1021".into();',
   '            assert!(encode_r2004_object_frame(&unknown, &names, 30).unwrap_err().contains("source block preview"));',
   '            let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(block))) = &mut unknown.body else { unreachable!() };',
   '            block.block_preview = None;',
   '            assert!(encode_r2004_object_frame(&unknown, &names, 30).unwrap_err().contains("source block preview"));',
   '        }',
   '        let body=object.body.unwrap();',
  ].join('\n'));
changes.set(extPath,legacyHead+dispatchTests);
if(process.argv.includes('--check')){
 const {default:P}=await import('web-tree-sitter');await P.init();const parser=new P();parser.setLanguage(await P.Language.load('node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm'));
 const graphql=await import('graphql'),protobuf=await import('protobufjs');
 for(const [path,content] of changes){if(path.endsWith('.rs')&&parser.parse(content).rootNode.hasError())throw Error('Rust syntax '+path);if(path.endsWith('.ts'))new Bun.Transpiler({loader:'ts'}).transformSync(content);if(path.endsWith('.json'))JSON.parse(content);if(path.endsWith('.graphql'))graphql.parse(content);if(path.endsWith('.proto'))(protobuf.parse??protobuf.default.parse)(content)}
 for(let offset=0;offset<8;offset++)for(let count=0;count<64;count++){const source=Uint8Array.from({length:count+2},(_,i)=>(i*73+19)&255),actual=Array.from({length:count},(_,i)=>offset===0?source[i]:((source[i]<<offset)|(source[i+1]>>(8-offset)))&255),expected=Array.from({length:count},(_,i)=>Array.from({length:8},(_,j)=>(source[(offset+i*8+j)>>3]>>(7-((offset+i*8+j)&7)))&1).reduce((a,b)=>(a<<1)|b,0));if(actual.some((v,i)=>v!==expected[i]))throw Error('unaligned preview byte mismatch')}
 const {default:Ajv}=await import('ajv');const definitions=JSON.parse(changes.get(base+'🧬️schema/🔣️.json')).definitions,validate=new Ajv({strict:false}).compile(definitions.blockPreview);for(const value of [{sourceVersion:'AC1018',bytes:[]},{sourceVersion:'AC1021',bytes:[0,255]}])if(!validate(value))throw Error('preview schema rejects valid value');for(const value of [{sourceVersion:'AC1024',bytes:[]},{sourceVersion:'AC1018',bytes:[256]},{sourceVersion:'AC1018'}])if(validate(value))throw Error('preview schema accepts invalid value');
 const {Database}=await import('bun:sqlite');const db=new Database(':memory:');const sql=changes.get(base+'🚪️io/🪶️sqlite/📸️snapshot/🗃️tables/🗄️.sql'),start=sql.indexOf('CREATE TABLE dwg_block_header_record ('),end=sql.indexOf('CREATE TABLE dwg_block_header_owned_entity_handle',start);db.run('CREATE TABLE dwg_table_record (id INTEGER PRIMARY KEY)');db.run(sql.slice(start,end));db.close();console.log('Rust/TS/JSON/GraphQL/protobuf syntax and independent SQLite DDL and JSON-schema cases passed');
}
console.log('Validated '+changes.size+' files');
