import { expect,test } from "bun:test";
import cases from "./native-name-publication-splice-cases.json";
import { PublicationOwner } from "./native-name-publication-splice.ts";

test("resident receipt gates the original source before Name staging",()=>{
 for(const row of cases){
  const original={document:"doc",mount:"mount",selectionGeneration:1,revision:"aa".repeat(32),instance:7,window:"inspector",locale:"en",entity:16,name:"Demo Wall"};
  const owner=new PublicationOwner(), token=owner.publish(original), live={...original,records:[{id:16,name:"Demo Wall"}]};
  let handle:object=token, cancelled=false;
  switch(row.mutation){
   case "forged":handle={};break; case "document":live.document="other";break;case "mount":live.mount="other";break;
   case "selection-generation":live.selectionGeneration++;break;case "revision-suffix":live.revision=live.revision.slice(0,63)+"b";break;
   case "instance":live.instance++;break;case "window":live.window="other";break;case "locale":live.locale="de";break;
   case "entity":live.entity++;break;case "preimage":live.records[0]!.name="changed";break;
   case "duplicate":live.records.push({...live.records[0]!});break;case "cancel":cancelled=true;break;case "retire":owner.retire();break;
  }
  expect(owner.admit(handle,live,cancelled),row.id).toBe(row.accept);
 }
});
