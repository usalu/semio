import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️encoded.json" with {type:"json"};
import {encodedAdministrativeRootV1} from "../🔤️entries/🟦️.ts";

test("only an encoded spelling of the administrative root is excluded",()=>{
 using db=new Database(":memory:");const oracle=db.query("select ? = ? as expected");
 for(const item of fixture.cases){expect(encodedAdministrativeRootV1(item.name)).toBe(item.excluded);expect(Boolean((oracle.get(Number(encodedAdministrativeRootV1(item.name)),Number(item.excluded)) as {expected:number}).expected)).toBe(true);}
});
