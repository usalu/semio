import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
const root="🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🔤️text";
test("prefixed octets agree with independent base64 and JSON codecs", async () => {
 const fixture=JSON.parse(await readFile(root+"/🧪️tests/🧫️fixtures/📦️prefix.json","utf8"));
 expect(new Ajv().validate({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:5,items:{type:"object",required:["id","prefix","octets","literal"],properties:{id:{type:"string"},prefix:{type:"string"},octets:{type:"array",items:{type:"integer",minimum:0,maximum:255}},literal:{type:"string"}}}}}},fixture)).toBe(true);
 const db=new Database(":memory:");
 const query=db.query("select json_extract(?1, '$') as value");
 for(const row of fixture.cases){const value=row.prefix+Buffer.from(row.octets).toString("base64");expect(JSON.stringify(value)).toBe(row.literal);expect((query.get(row.literal) as {value:string}).value).toBe(value);}
 db.close();
 const source=(await readFile(root+"/🦀️.rs","utf8")).replace(/\s+/g,"");
 for(const part of ["PrefixedOctets{prefix:&'staticstr,source:ArtifactCanonicalOctetSource<'a>}","prefix.as_bytes().get(*offset)","Self::Octets(source).next_byte(chunk,&mutoctet_offset)",'formatter.debug_struct("PrefixedOctets")']) expect(source).toContain(part);
 const tree=(await readFile("🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs","utf8")).replace(/\s+/g,"");
 for(const part of ["ArtifactCanonicalJsonText::PrefixedOctets{prefix,source}","prefix.len().saturating_sub(frame.text.offset).saturating_mul(6)","prefixed_octet_text_run(&mutframe.text,prefix,source,&mutoutput[..window])?", "octet_text_run(state,source,&mutoutput[at..])"]) expect(tree).toContain(part);

});
