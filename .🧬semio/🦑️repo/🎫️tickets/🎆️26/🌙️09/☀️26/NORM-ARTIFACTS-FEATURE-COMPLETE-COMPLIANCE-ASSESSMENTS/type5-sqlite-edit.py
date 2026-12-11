"""📇 Add Type 5 evidence ownership to the ISO 16757 SQLite projection."""
from pathlib import Path

root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot'

def replace(path, changes):
    value = path.read_text(encoding='utf-8')
    for old, new in changes:
        assert value.count(old) == 1, (path, old[:100], value.count(old))
        value = value.replace(old, new, 1)
    path.write_text(value, encoding='utf-8')

sql = base / '🗄️.sql'
value = sql.read_text(encoding='utf-8')
assert 'CREATE TABLE iso16757_product_type5' not in value
for table, owner, parent in [('product_type5','product_id','product'),('variant_type5','variant_id','product_variant')]:
    value += f"CREATE TABLE iso16757_{table} (id INTEGER PRIMARY KEY, {owner} INTEGER NOT NULL UNIQUE REFERENCES iso16757_{parent}(id), ordinal INTEGER NOT NULL CHECK(ordinal=0), geometry_id TEXT NOT NULL, result TEXT CHECK(result IN ('Recognized','NotRecognized')), assessed_class_id TEXT, assessed_geometry_fingerprint TEXT, assessor TEXT, assessed_at TEXT, CHECK ((result IS NULL AND assessed_class_id IS NULL AND assessed_geometry_fingerprint IS NULL AND assessor IS NULL AND assessed_at IS NULL) OR (result IS NOT NULL AND assessed_class_id IS NOT NULL AND assessed_geometry_fingerprint IS NOT NULL AND assessor IS NOT NULL AND assessed_at IS NOT NULL)));\n"
sql.write_text(value, encoding='utf-8')

rust = base / '🦀️.rs'
write = '''fn type5(p:&mut Projection<'_,'_>,table:&str,owner:i64,v:&Option<part_1::Type5Evidence>)->Result<(),ValueError>{if let Some(v)=v{let (result,class,fingerprint,assessor,at)=match &v.recognition{Some(r)=>(Cell::Text(match r.result{part_1::RecognitionResult::Recognized=>"Recognized",part_1::RecognitionResult::NotRecognized=>"NotRecognized"}),Cell::Text(&r.assessed_class_id),Cell::Text(&r.assessed_geometry_fingerprint),Cell::Text(&r.assessor),Cell::Text(&r.assessed_at)),None=>(Cell::Null,Cell::Null,Cell::Null,Cell::Null,Cell::Null)};p.insert(table,&[Cell::Integer(owner),Cell::Integer(0),Cell::Text(&v.geometry_id),result,class,fingerprint,assessor,at])?;}Ok(())}\n'''
read = '''fn read_type5(reader:&mut Reader<'_>,table:&'static str,owner:i64,c:&mut SqliteSnapshotControl<'_>)->Result<Option<part_1::Type5Evidence>,ValueError>{let rows=reader.ordered(table,owner,c)?;if rows.len()>1{return Err(invalid("ISO repeated Type 5 evidence"));}let Some(r)=rows.first() else{return Ok(None)};let result=optional_text(*r,4,c)?;let class=optional_text(*r,5,c)?;let fingerprint=optional_text(*r,6,c)?;let assessor=optional_text(*r,7,c)?;let at=optional_text(*r,8,c)?;let recognition=match(result,class,fingerprint,assessor,at){(None,None,None,None,None)=>None,(Some(result),Some(assessed_class_id),Some(assessed_geometry_fingerprint),Some(assessor),Some(assessed_at))=>Some(part_1::RecognitionAssessment{result:match result.as_str(){"Recognized"=>part_1::RecognitionResult::Recognized,"NotRecognized"=>part_1::RecognitionResult::NotRecognized,_=>return Err(invalid("ISO recognition result differs"))},assessed_class_id,assessed_geometry_fingerprint,assessor,assessed_at}),_=>return Err(invalid("ISO incomplete recognition assessment"))};Ok(Some(part_1::Type5Evidence{geometry_id:text(*r,3,c)?,recognition}))}\n'''
replace(rust, [
    ('fn ordinal(n:usize)', write+'fn ordinal(n:usize)'),
    ('fn reader<\'a>(', read+"fn reader<'a>("),
    ('r.add(d,"iso16757_extension_member",5,&[],true,c)?;Ok(r)', 'r.add(d,"iso16757_extension_member",5,&[],true,c)?;r.add(d,"iso16757_product_type5",9,&[],true,c)?;r.add(d,"iso16757_variant_type5",9,&[],true,c)?;Ok(r)'),
    ('Cell::Integer(name)])?;for(k,a)in v.parameter_domains', 'Cell::Integer(name)])?;type5(p,"iso16757_product_type5",id,&v.type5)?;for(k,a)in v.parameter_domains'),
    ('optional(&a.geometry_id)])?;for(i,(key,value))in a.parameter_values', 'optional(&a.geometry_id)])?;type5(p,"iso16757_variant_type5",variant,&a.type5)?;for(i,(key,value))in a.parameter_values'),
    ('static_properties:Vec::new()});let target=out.catalogue.products', 'static_properties:Vec::new(),type5:read_type5(&mut reader,"iso16757_product_type5",v.rowid,c)?});let target=out.catalogue.products'),
    ('property_values:Vec::new()});let variant=target.variants', 'property_values:Vec::new(),type5:read_type5(&mut reader,"iso16757_variant_type5",a.rowid,c)?});let variant=target.variants'),
])

ts = base / '🟦️.ts'
type5 = 'export type Iso16757SqliteType5={geometryId:string;recognition:{result:"Recognized"|"NotRecognized";assessedClassId:string;assessedGeometryFingerprint:string;assessor:string;assessedAt:string}|null};\n'
write_ts = '''async function writeType5(p:ArtifactSqliteProjection,table:string,owner:bigint,v:Iso16757SqliteType5|null):Promise<void>{if(v===null)return;fields(v,["geometryId","recognition"]);const r=v.recognition;if(r!==null)fields(r,["result","assessedClassId","assessedGeometryFingerprint","assessor","assessedAt"]);await insert(p,table,[owner,0n,text(v.geometryId),r===null?null:choice(r.result,["Recognized","NotRecognized"]),r===null?null:text(r.assessedClassId),r===null?null:text(r.assessedGeometryFingerprint),r===null?null:text(r.assessor),r===null?null:text(r.assessedAt)])}\n'''
read_ts = '''async function readType5(reader:Reader,table:string,owner:bigint):Promise<Iso16757SqliteType5|null>{const rows=await reader.ordered(table,owner);if(rows.length>1)throw Error("ISO repeated Type 5 evidence");const r=rows[0];if(!r)return null;const absent=[4,5,6,7,8].map(i=>nullable(r,i));if(absent.some(Boolean)&&!absent.every(Boolean))throw Error("ISO incomplete recognition assessment");return{geometryId:artifactSqliteText(r,3),recognition:absent[0]?null:{result:choice(artifactSqliteText(r,4),["Recognized","NotRecognized"]),assessedClassId:artifactSqliteText(r,5),assessedGeometryFingerprint:artifactSqliteText(r,6),assessor:artifactSqliteText(r,7),assessedAt:artifactSqliteText(r,8)}}}\n'''
replace(ts, [
    ('export type Iso16757SqliteVariant=',type5+'export type Iso16757SqliteVariant='),
    ('geometryId:string|null};\nexport type Iso16757SqliteProduct=', 'geometryId:string|null;type5:Iso16757SqliteType5|null};\nexport type Iso16757SqliteProduct='),
    ('staticProperties:Iso16757SqlitePropertyValue[]};\nexport type Iso16757SqliteDefinition=', 'staticProperties:Iso16757SqlitePropertyValue[];type5:Iso16757SqliteType5|null};\nexport type Iso16757SqliteDefinition='),
    ('async function writeNames(',write_ts+'async function writeNames('),
    ('async function readNames(',read_ts+'async function readNames('),
    ('["extension_member",5,[],true]\n', '["extension_member",5,[],true],["product_type5",9,[],true],["variant_type5",9,[],true]\n'),
    ('fields(v,["id","seriesId","names","parameterDomains","variants","staticProperties"])','fields(v,["id","seriesId","names","parameterDomains","variants","staticProperties","type5"])'),
    ('await writeNames(p,v.names)]);for(let k=0;k<v.parameterDomains', 'await writeNames(p,v.names)]);await writeType5(p,"iso16757_product_type5",id,v.type5);for(let k=0;k<v.parameterDomains'),
    ('fields(a,["id","parameterValues","propertyValues","articleNumber","geometryId"])','fields(a,["id","parameterValues","propertyValues","articleNumber","geometryId","type5"])'),
    ('optional(a.articleNumber),optional(a.geometryId)]);let i=0;', 'optional(a.articleNumber),optional(a.geometryId)]);await writeType5(p,"iso16757_variant_type5",variant,a.type5);let i=0;'),
    ('geometryId:readOptional(a,5),parameterValues,propertyValues})','geometryId:readOptional(a,5),parameterValues,propertyValues,type5:await readType5(reader,"variant_type5",a.rowid)})'),
    ('parameterDomains,variants,staticProperties})','parameterDomains,variants,staticProperties,type5:await readType5(reader,"product_type5",v.rowid)})'),
])
