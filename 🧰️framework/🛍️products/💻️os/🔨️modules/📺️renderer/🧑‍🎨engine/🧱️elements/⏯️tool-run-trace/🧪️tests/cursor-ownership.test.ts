import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./cursor-ownership.json" with {type:"json"};
import { claimTraceCursor,toolRunTraceCursorViewState } from "../🟦️.tsx";

test("cursor echoes belong to a shell root and the latest live window claim",()=>{
 const db=new Database(":memory:"),roots={left:{},right:{}},claims=new Map<string,ReturnType<typeof claimTraceCursor>>(),keys=new Map<string,{root:string;window:string}>();
 db.run("CREATE TABLE claims(root TEXT, window TEXT, owner TEXT, value INTEGER, PRIMARY KEY(root,window))");
 try{for(const action of fixture.actions){
  if(action.op==="claim"){const root=action.root as keyof typeof roots,id=action.id!,window=action.window!;claims.set(id,claimTraceCursor(roots[root],window));keys.set(id,{root,window});db.run("INSERT OR REPLACE INTO claims VALUES(?,?,?,NULL)",[root,window,id]);}
  else if(action.op==="publish"){const id=action.id!,key=keys.get(id)!;claims.get(id)!.publish({run:BigInt(action.run!),generation:0,page:1});db.run("UPDATE claims SET value=? WHERE root=? AND window=? AND owner=?",[action.run!,key.root,key.window,id]);}
  else if(action.op==="release"){const id=action.id!,key=keys.get(id)!;claims.get(id)!.release();db.run("DELETE FROM claims WHERE root=? AND window=? AND owner=?",[key.root,key.window,id]);}
  else {const root=action.root as keyof typeof roots,expected=(db.query("SELECT value FROM claims WHERE root=? AND window=?").get(root,"same") as {value:number|null}|null)?.value??null;expect(expected).toBe(action.expected);expect(toolRunTraceCursorViewState(roots[root],["same"]).same?.run??null).toBe(expected);}
 }}finally{db.close();}
});
