import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./sentence-cases.json" with {type:"json"};
import {serviceRefusalSentenceV1,serviceRefusalTextV1} from "../🟦️.ts";

test("service refusal strings share the error mapping and preserve localized copy",()=>{
 const db=new Database(":memory:"),sql=db.query("select case when ?1='inference.capacity' then 'capacity' when ?1 in ('installed-service.unavailable','inference-proposal: exact document owner required','inference-proposal: authenticated authority required') then 'unserved' else null end kind");
 const text={capacity:{en:"The service is busy. Try again shortly.",de:"Der Dienst ist ausgelastet. Versuchen Sie es in Kürze erneut."},unserved:{en:"This command needs a document in a shared space. Documents that are kept only on this device cannot use it.",de:"Dieser Befehl braucht ein Dokument in einem gemeinsamen Bereich. Dokumente, die nur auf diesem Gerät liegen, können ihn nicht nutzen."}};
 try{for(const row of cases){const kind=(sql.get(row.message) as {kind:keyof typeof text|null}).kind;expect(kind).toBe(row.kind);for(const locale of ["en","de-CH"]){const expected=kind===null?null:text[kind][locale==="en"?"en":"de"];expect(serviceRefusalSentenceV1(row.message,locale)).toBe(expected);expect(serviceRefusalTextV1(new Error(row.message),locale)).toBe(expected);}}for(const value of ["inference.capacity",null,{},42])expect(serviceRefusalTextV1(value,"en")).toBeNull();}finally{db.close();}
});
