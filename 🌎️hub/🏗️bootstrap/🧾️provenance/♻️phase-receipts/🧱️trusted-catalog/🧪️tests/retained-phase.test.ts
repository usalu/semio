import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import * as catalog from "../🟦️.ts";
import Ajv from "ajv";
import fixture from "./retained-phase.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("retained phase keys bind cut, tools and Host",()=>{
 const key=(catalog as any).catalogRetainedGenerationIdV1;expect(typeof key).toBe("function");
 const selection=[{pluginId:"unit",cargoPackage:"unit",componentPackageId:"semio:unit",outputName:"unit.wasm",linkedCodecRegistry:null,opensDocuments:true}],asset=fixture.digests,host=fixture.hostSha256,base=key(selection,asset,host),db=new Database(":memory:");
 try{expect(new Ajv().validate(schema,{assets:asset,hostSha256:host})).toBe(true);expect(key(selection,asset,host)).toBe(base);for(const field of Object.keys(asset)){const changed={...asset,[field]:fixture.mutation},other=key(selection,changed,host);expect(Boolean(db.query("select ? <> ?").values(base,other)[0][0])).toBe(true);}expect(key(selection,asset,fixture.mutation)).not.toBe(base);expect(key([{...selection[0],opensDocuments:false}],asset,host)).not.toBe(base);expect(()=>key(selection,asset,"broken")).toThrow();expect(()=>key(selection,{...asset,sourceDigest:"bad"},host)).toThrow();}finally{db.close();}
});
