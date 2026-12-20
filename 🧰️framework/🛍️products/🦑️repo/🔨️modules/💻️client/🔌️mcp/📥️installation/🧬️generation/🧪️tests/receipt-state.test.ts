import {expect,test} from "bun:test";
import Ajv from "ajv";
import vectors from "./receipt-state.json";
import vectorSchema from "./receipt-state.schema.json";
import releaseSchema from "../../../🔨️build/📦️release/🔣️.json";

const digest=(character:string)=>character.repeat(64);
const valid=()=>({version:1,source:digest("1"),lock:digest("2"),configuration:digest("3"),toolchain:digest("4"),toolchainIdentity:digest("5"),recipe:digest("6"),plan:digest("7"),observation:digest("8"),binary:{name:"repo",sha256:digest("9"),bytes:10}}) as Record<string,unknown>;

function mutate(mutation:string):Uint8Array|undefined{
 const row=valid(),text=JSON.stringify(row)+"\n";
 if(mutation==="remove")return undefined;
 if(mutation==="truncate")return new TextEncoder().encode(text.slice(0,text.length/2));
 if(mutation==="invalid-utf8")return Uint8Array.from([0x7b,0xff,0xfe,0x7d]);
 if(mutation==="add-key")row.unexpected=true;
 if(mutation==="drop-key")delete row.toolchainIdentity;
 return new TextEncoder().encode(JSON.stringify(row)+"\n");
}

function closed(bytes:Uint8Array|undefined):boolean{
 if(bytes===undefined)return false;
 try{return new Ajv({strict:false}).compile(releaseSchema)(JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)));}catch{return false;}
}

test("receipt state vectors have a closed schema",()=>{
 const validate=new Ajv({strict:false}).compile(vectorSchema);
 expect(validate(vectors)).toBe(true);
 expect(validate({...vectors,states:[{...vectors.states[0],unexpected:true}]})).toBe(false);
});

test("an independent validator agrees with the closedness each vector declares",()=>{
 for(const row of vectors.states)expect(closed(mutate(row.mutation))).toBe(row.closed);
});

test("every refusal vector names both languages",()=>{
 for(const row of vectors.states.filter(row=>row.english!==""))expect(row.german).not.toBe("");
});
