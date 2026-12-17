import {test, expect} from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./🔣️.json";
import fixture from "../../🧪️tests/🧫️fixtures/📦️original-wire/🔣️.json";

test("original JSON messages match the portable schema", () => {
 const ajv = new Ajv2020({strict:true});
 ajv.addSchema(schema, "original");
 for (const kind of ["client", "server"] as const) {
  const validate = ajv.compile({$ref:`original#/$defs/${kind}`});
  for (const row of fixture[kind]) expect(validate(row.frame), `${row.name}: ${JSON.stringify(validate.errors)}`).toBe(true);
 }
 const client=ajv.compile({$ref:"original#/$defs/client"});
 expect(client({OriginalRead:{request_id:1,offset:0,length:0}})).toBe(false);
 expect(client({OriginalCancel:{request_id:9007199254740992}})).toBe(false);
 expect(client({OriginalCancel:{request_id:1,extra:true}})).toBe(false);
});

test("upload fixtures and boundaries obey the schema", async () => {
 const fixture = (await import("./📥️upload.json")).default;
 const ajv=new Ajv2020({strict:true}); ajv.addSchema(schema,"original");
 for(const kind of ["client","server"] as const){const validate=ajv.compile({$ref:`original#/$defs/${kind}`});for(const row of fixture[kind])expect(validate(row.frame),row.name).toBe(true);}
 const validate=ajv.compile({$ref:"original#/$defs/client"});
 const frame=structuredClone(fixture.client[0].frame) as any;
 for(const [length,media_type] of [[0,"image/png"],[1048577,"image/png"],[1,"image /png"]] as const){frame.OriginalUploadOpen.length=length;frame.OriginalUploadOpen.media_type=media_type;expect(validate(frame)).toBe(false);}
});

test("upload TypeScript codec round trips neutral messages", async () => {
 const fixture=(await import("./📥️upload.json")).default;
 const codec=await import("./📥️upload");
 for(const row of fixture.client){const m=codec.decodeUploadClient(JSON.stringify(row.frame));expect(m,row.name).toEqual(row.frame);expect(codec.decodeUploadClient(codec.encodeUploadClient(m!)!)).toEqual(m);}
 for(const row of fixture.server){const m=codec.decodeUploadServer(JSON.stringify(row.frame));expect(m,row.name).toEqual(row.frame);expect(codec.decodeUploadServer(codec.encodeUploadServer(m!)!)).toEqual(m);}
 expect(codec.decodeUploadClient('{"OriginalUploadPage":{"request_id":1,"offset":0,"bytes":[]}}')).toBeUndefined();
});
