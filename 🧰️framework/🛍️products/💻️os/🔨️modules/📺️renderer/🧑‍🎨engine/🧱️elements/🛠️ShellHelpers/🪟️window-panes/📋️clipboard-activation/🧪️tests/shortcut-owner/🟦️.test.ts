import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./📋️schema.json" with {type:"json"};
import rows from "./🔣️.json" with {type:"json"};
import {appOwnsWorkspaceClipboardShortcutV1} from "../../🟦️.ts";

test("clipboard shortcut has one app owner without cancelling native paste",()=>{
 expect(new Ajv().validate(schema,rows)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of rows.cases){
  const address={owner:{app:{pluginId:row.owner,appId:"editor"}},commandId:row.command};
  const event={key:row.key,ctrlKey:row.mod,metaKey:false,shiftKey:false,altKey:false};
  const actual=appOwnsWorkspaceClipboardShortcutV1({address,target:{pluginId:"sourcing",appId:"editor"},bindings:[{action:row.binding,chords:[row.chord]}],event,reserved:new Set(row.reserved?[row.chord]:[])});
  const sql=db.query("select ?1='sourcing' and ?2=?3 and ?4='mod+v' and ?5=0 as owned").get(row.owner,row.command,row.binding,row.chord,row.reserved?1:0) as {owned:number};
  expect(actual,row.id).toBe(Boolean(sql.owned));expect(actual,row.id).toBe(row.owned);
 }}finally{db.close();}
});

test("both listener orders leave one app dispatch and native paste",()=>{
 for(const order of [["command","app"],["app","command"]]){
  const target=new EventTarget(),key=new Event("keydown",{cancelable:true});
  Object.assign(key,{key:"v",ctrlKey:true,metaKey:false,shiftKey:false,altKey:false});
  const address={owner:{app:{pluginId:"sourcing",appId:"editor"}},commandId:"paste"};
  const input={address,target:{pluginId:"sourcing",appId:"editor"},bindings:[{action:"paste",chords:["mod+v"]}],event:key as KeyboardEvent,reserved:new Set<string>()};
  let app=0,command=0,native=0;
  for(const name of order)target.addEventListener("keydown",()=>{if(name==="app")app++;else if(!appOwnsWorkspaceClipboardShortcutV1(input))command++;});
  target.addEventListener("paste",()=>native++);target.dispatchEvent(key);if(!key.defaultPrevented)target.dispatchEvent(new Event("paste"));
  expect({app,command,native,prevented:key.defaultPrevented}).toEqual({app:1,command:0,native:1,prevented:false});
 }
});
