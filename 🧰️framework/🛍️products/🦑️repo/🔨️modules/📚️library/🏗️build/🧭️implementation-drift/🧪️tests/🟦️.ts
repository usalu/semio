/** 🧭️ Pins that drift of already loaded implementation files is information, never a failure. */
import {test,expect} from "bun:test";
import {observeImplementationDriftV1} from "../🟨️.mjs";
import catalog from "../../📖️texts/🔣️.json" with {type:"json"};

const cases=[
 {id:"same",current:()=>"a",said:0},
 {id:"moved",current:()=>"b",said:1},
 {id:"unreadable",current:()=>{throw new Error("ENOENT");},said:1},
];
for(const row of cases)test("drift case "+row.id+" returns the loaded identity",()=>{
 const said:string[]=[];
 expect(observeImplementationDriftV1("unit-"+row.id,"a",row.current,(key:string)=>said.push(key))).toBe("a");
 expect(said.length).toBe(row.said);
 observeImplementationDriftV1("unit-"+row.id,"a",row.current,(key:string)=>said.push(key));
 expect(said.length).toBe(row.said);
});

test("the drift text exists in en and de",()=>{
 const message=(catalog.messages as Record<string,{en:string;de:string}>)["implementation.drift"];
 expect(message.en).toContain("{unit}");expect(message.de).toContain("{unit}");
});
