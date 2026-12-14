import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./issued.json" with {type:"json"};
import {sameRepositoryCompilerEnvironmentV1} from "../🟦️.ts";
import {admitRepositoryCargoConfigurationEnvironmentV1} from "../../⚙️configuration/🟦️.ts";

test("issued compiler environment matches all flag sources against SQLite",()=>{const db=new Database(":memory:");try{for(const row of rows){const expected=db.query<{same:number},[string,string]>(`select not exists(select 1 from (select key,value from json_each(?1) union all select key,value from json_each(?2)) where (key in ('RUSTFLAGS','RUSTDOCFLAGS','CARGO_ENCODED_RUSTFLAGS','CARGO_ENCODED_RUSTDOCFLAGS','CARGO_BUILD_RUSTFLAGS','CARGO_BUILD_RUSTDOCFLAGS') or key glob 'CARGO_TARGET_*_RUSTFLAGS' or key glob 'CARGO_TARGET_*_RUSTDOCFLAGS') and json_extract(?1,'$."'||key||'"') is not json_extract(?2,'$."'||key||'"')) same`).get(JSON.stringify(row.left),JSON.stringify(row.right))!;expect(Boolean(expected.same)).toBe(row.same);expect(sameRepositoryCompilerEnvironmentV1(row.left,row.right)).toBe(row.same);}}finally{db.close();}});
test("copied configuration data cannot authorize flags",async()=>{await expect(admitRepositoryCargoConfigurationEnvironmentV1({environment:rows[0]!.left} as any,rows[0]!.left,{} as any,{} as any)).rejects.toThrow();});
