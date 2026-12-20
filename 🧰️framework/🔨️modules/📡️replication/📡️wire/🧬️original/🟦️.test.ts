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

test("read TypeScript codec round trips neutral messages", async () => {
 const codec=await import("./📖️read");
 for(const row of fixture.client){const m=codec.decodeOriginalClient(JSON.stringify(row.frame));expect(m,row.name).toEqual(row.frame);expect(codec.decodeOriginalClient(codec.encodeOriginalClient(m!)!)).toEqual(m);}
 for(const row of fixture.server){const m=codec.decodeOriginalServer(JSON.stringify(row.frame));expect(m,row.name).toEqual(row.frame);expect(codec.decodeOriginalServer(codec.encodeOriginalServer(m!)!)).toEqual(m);}
 expect(codec.decodeOriginalClient('{"OriginalRead":{"request_id":1,"offset":0,"length":0}}')).toBeUndefined();
 expect(codec.decodeOriginalServer('{"OriginalProgress":{"request_id":1,"verified_bytes":2,"total_bytes":1}}')).toBeUndefined();
});

test("original wire refuses duplicate object names before schema validation", async () => {
 const read=await import("./📖️read");
 const upload=await import("./📥️upload");
 const ajv=new Ajv2020({strict:true}); ajv.addSchema(schema,"original");
 const cases=[
  ["client",read.decodeOriginalClient,String.raw`{"OriginalCancel":{"request_id":1,"request\u005fid":2}}`],
  ["server",read.decodeOriginalServer,'{"OriginalClosed":{"request_id":1},"OriginalClosed":{"request_id":2}}'],
  ["client",upload.decodeUploadClient,'{"OriginalUploadCommit":{"request_id":1,"request_id":2}}'],
  ["server",upload.decodeUploadServer,'{"OriginalUploadClosed":{"request_id":1,"request_id":2}}'],
 ] as const;
 for(const [kind,decode,text] of cases){
  expect(ajv.compile({$ref:`original#/$defs/${kind}`})(JSON.parse(text))).toBe(true);
  expect(decode(text)).toBeUndefined();
 }
});
