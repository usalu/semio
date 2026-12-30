import { test, expect } from "bun:test";
import Ajv from "ajv";
import f from "./photo-media-mutation.json";
import schema from "./photo-media-schema.json";
test("media mutation and inverse preserve photo identity and independent metadata", () => {
 const mutation={mutation:"changeImageMedia",objectId:f.objectId,imageId:f.imageId,...f.after}; const validateMutation=new Ajv().compile(schema);expect(validateMutation(mutation)).toBe(true);expect(validateMutation({...mutation,width:0})).toBe(false);
 const media={type:"object",required:["uri","mediaType"],additionalProperties:false,properties:{uri:{type:"string",minLength:1},mediaType:{type:"string",minLength:1},byteLength:{type:"integer",minimum:1},sha256:{type:"string",pattern:"^[0-9a-f]{64}$"}}};
 const content={type:"object",required:["media"],additionalProperties:false,properties:{media,width:{type:"integer",minimum:1},height:{type:"integer",minimum:1}}};
 const valid=new Ajv().compile(content);expect(valid(f.before)).toBe(true);expect(valid(f.after)).toBe(true);
 const original={id:f.imageId,caption:f.caption,camera:f.camera,...f.before};
 const replace=(photo:any, content:any)=>{ const {media,width,height,...other}=photo; return {...other,...structuredClone(content)}; };
 const changed=replace(original,f.after); const restored=replace(changed,f.before);
 expect(changed.id).toBe(original.id);expect(changed.caption).toBe(original.caption);expect(changed.camera).toEqual(original.camera);expect(restored).toEqual(original);
 expect(valid({...f.after,width:0})).toBe(false);
 const withoutWidth=replace(changed,{media:f.after.media,height:3});expect(Object.hasOwn(withoutWidth,"width")).toBe(false);
});
