import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../../🔣️.json" with {type:"json"};

test("publication pointer and command allow a closed non-null source cut",()=>{
 const ajv=new Ajv({strict:true}),copy=structuredClone(schema);delete copy.$ref;ajv.addSchema(copy);const id=copy.$id,pointer=ajv.compile({$ref:`${id}#/$defs/TrustedCatalogCurrentPointerV1`}),command=ajv.compile({$ref:`${id}#/$defs/TrustedCatalogPublicationCommandV1`});
 const p={profileId:"fixture",generationId:"1".repeat(64),bundleSha256:"2".repeat(64),publicationRevision:"1"},c={schema:"semio.hub.trusted-catalog-publication/v1",requestId:"1".repeat(32),profileId:"fixture",generationId:"1".repeat(64),bundleSha256:"2".repeat(64),expectedCurrentSha256:null};
 for(const [check,value] of [[pointer,p],[command,c]] as const){expect(check(value)).toBe(true);expect(check({...value,sourceCutDigest:"3".repeat(64)})).toBe(true);expect(check({...value,sourceCutDigest:null})).toBe(false);expect(check({...value,sourceCutDigest:"oops"})).toBe(false);}
});
