import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {retainedCatalogRootFromDataV1} from "../🗂️catalog/🟦️.ts";
import fixture from "./retained-catalog.json" with {type:"json"};

test("retained catalog is selected only from the registered owner's closed publication data",()=>{
 const db=new Database(":memory:");
 const owner=fixture.owner,authored=fixture.authored,generated=fixture.generated,files=new Map<string,string>([["application/catalog/publication/🔣️.json",JSON.stringify(authored)],["application/catalog/generated/📣️publication.json",JSON.stringify(generated)]]);
 const kinds=new Map<string,string>([["application","directory"],[owner.sourcePath,"file"],...[...files.keys()].map(path=>[path,"file"] as [string,string])]);
 const ports={kind:(path:string)=>kinds.get(path)??null,readText:(path:string)=>{const value=files.get(path);if(value===undefined)throw Error("Missing file");return value;}};
 try{
  expect(retainedCatalogRootFromDataV1([owner],ports)).toBe("application/catalog/generated");
  for(const bad of [{...authored,outputRoot:"foreign/generated"},{...authored,ownerRoot:"foreign/catalog",outputRoot:"foreign/catalog/generated"},{...authored,extra:true}]){
   files.set("application/catalog/publication/🔣️.json",JSON.stringify(bad));expect(()=>retainedCatalogRootFromDataV1([owner],ports)).toThrow();
  }
  files.set("application/catalog/publication/🔣️.json",JSON.stringify(authored));files.set("application/catalog/generated/📣️publication.json",JSON.stringify({...generated,outputRoot:"application/catalog/other"}));expect(()=>retainedCatalogRootFromDataV1([owner],ports)).toThrow();
  files.set("application/catalog/generated/📣️publication.json","{");expect(()=>retainedCatalogRootFromDataV1([owner],ports)).toThrow();
  files.set("application/catalog/generated/📣️publication.json",JSON.stringify(generated));expect(()=>retainedCatalogRootFromDataV1([owner,owner],ports)).toThrow();expect(()=>retainedCatalogRootFromDataV1([{...owner,sourcePath:"other/publication/🟦️.ts"}],ports)).toThrow();kinds.set(owner.sourcePath,"symlink");expect(()=>retainedCatalogRootFromDataV1([owner],ports)).toThrow();
  expect(db.query("select json_extract(?, '$.outputRoot') = json_extract(?, '$.outputRoot') as equal").get(JSON.stringify(authored),JSON.stringify(generated))).toEqual({equal:1});
 }finally{db.close();}
});
