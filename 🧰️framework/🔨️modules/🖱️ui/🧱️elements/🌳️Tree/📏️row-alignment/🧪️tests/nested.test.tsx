import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import * as React from "react";
import {renderToStaticMarkup} from "react-dom/server";
import Ajv from "ajv";
import rows from "./nested.json";
import schema from "./nested.schema.json";
import {TreeContext,TreeNestedProvider} from "../🟦️.tsx";

test("nested rows inherit alignment and extend the exact ancestry",()=>{
 expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);const db=new Database(":memory:");
 try{for(const row of rows){let observed: React.ContextType<typeof TreeContext>|undefined;const Capture=()=>{observed=React.useContext(TreeContext);return null};const input={level:row.level,isLastAtLevel:row.ancestors,showLines:row.showLines,isTree:row.isTree,indentMultiplier:row.indentMultiplier,direction:row.direction as "up"|"down"};renderToStaticMarkup(<TreeContext.Provider value={input}><TreeNestedProvider isLast={row.last}><Capture/></TreeNestedProvider></TreeContext.Provider>);const oracle=db.query("select json_insert(json(?), '$[#]', json(?)) as ancestry, ?+1 as level").get(JSON.stringify(row.ancestors),JSON.stringify(row.last),row.level) as {ancestry:string;level:number};expect(observed).toEqual({...input,level:oracle.level,isLastAtLevel:JSON.parse(oracle.ancestry)});expect(input.isLastAtLevel).toEqual(row.ancestors)}}finally{db.close()}
});
