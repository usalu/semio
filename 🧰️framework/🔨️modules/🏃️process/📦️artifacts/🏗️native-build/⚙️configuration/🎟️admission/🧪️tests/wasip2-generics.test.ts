import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readCargoCompilerConfigurationV1,admitCargoEffectiveCompilerFlagsV1,UnownedCargoCompilerFlagErrorV1} from "../🟦️.ts";
import fixture from "./wasip2-generics.json" with {type:"json"};

test("only the authored wasip2 rustc generics setting is admitted",()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){const expected=Boolean(db.query("select ?='wasm32-wasip2' and ?='rustflags' and ?='share-generics=yes'").values(row.target,row.receiver,row.value)[0]![0]);expect(expected).toBe(row.accepted);const run=()=>readCargoCompilerConfigurationV1(JSON.stringify({target:{[row.target]:{[row.receiver]:["-Z",row.value]}}}));if(expected)expect(run().sources[0]?.flags).toEqual(["-Z",row.value]);else expect(run).toThrow(UnownedCargoCompilerFlagErrorV1);}expect(()=>readCargoCompilerConfigurationV1(JSON.stringify({build:{rustflags:["-Z","share-generics=yes"]}}))).toThrow();expect(()=>readCargoCompilerConfigurationV1(JSON.stringify({env:{CARGO_TARGET_WASM32_WASIP2_RUSTFLAGS:"-Z share-generics=yes"}}))).toThrow();}finally{db.close();}
});

test("effective flags retain only the selected exact target's authority",()=>{
 const flags=["-Z","threads=0","-Z","share-generics=yes"],db=new Database(":memory:");
 try{for(const row of fixture.effective){const expected=Boolean(db.query("select ?='wasm32-wasip2' and ?=1 and ?=0").values(row.target,Number(row.exact),Number(row.override))[0]![0]);expect(expected).toBe(row.accepted);const run=()=>admitCargoEffectiveCompilerFlagsV1(flags,"rustc",row.target,row.exact?flags:["-Z","threads=0"],row.override);if(expected)expect(run).not.toThrow();else expect(run).toThrow(row.exact?UnownedCargoCompilerFlagErrorV1:"Authored Cargo compiler flags required");}}finally{db.close();}
});
