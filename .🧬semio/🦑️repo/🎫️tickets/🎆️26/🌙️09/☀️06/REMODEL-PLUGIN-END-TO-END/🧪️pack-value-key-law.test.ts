import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import Ajv from "ajv";
const owner="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/pack-value.rs";
test("Pack Value accepts only contiguous intrinsic keys",async()=>{
 const fixture=JSON.parse(await readFile(new URL("./🧫️pack-value-key-law.json",import.meta.url),"utf8"));
 expect(new Ajv().validate({type:"object",required:["keys"],properties:{keys:{type:"array",minItems:4,items:{type:"object",required:["kind","accepted"],properties:{kind:{type:"string"},accepted:{type:"boolean"}}}}}},fixture)).toBe(true);
 const source=await readFile(owner,"utf8"), body=source.slice(source.indexOf("fn intrinsic_key("),source.indexOf("impl<M:ArtifactCanonicalJsonTree,const RECORD:bool,const TAGGED_KEY:bool> FieldProjectionSource"));
 for(const row of fixture.keys){expect(body).toContain("Text::"+row.kind);expect(row.accepted).toBe(row.kind==="Contiguous");}
 expect(body).toContain("UnsupportedOwner");expect(source).toContain("intrinsic_key(&PrefixedKeyFixture,0).is_err()");
});
