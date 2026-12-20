import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("every request option consumed by Rust is declared and optional retained fields validate",()=>{
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),options=schema.definitions.Configuration.const.options as Record<string,string>;
 for(const match of source.matchAll(/option\("([^"]+)"\)/g))expect(options[match[1]!],match[1]).toBeString();
 const validate=new Ajv({strict:false}).compile(schema.definitions.Request),base={version:1,store:"shared",configuration:"prototype",parallelism:1,kind:"compile",cargo:["test"]};
 expect(validate(base)).toBe(true);
 expect(validate({...base,sourceDigest:"a".repeat(64),releaseTransaction:true})).toBe(true);
 expect(validate({...base,sourceDigest:"bad"})).toBe(false);
});
