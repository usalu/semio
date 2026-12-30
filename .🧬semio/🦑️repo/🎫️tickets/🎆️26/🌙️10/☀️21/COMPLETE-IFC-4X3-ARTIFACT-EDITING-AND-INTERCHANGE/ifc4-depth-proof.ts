import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import cases from "./ifc4-depth-cases.json";

/** 📐 Prove the fixture identity and replace its exclusive positive depth token. */
export function editFixture(source: string, value: string): string {
 if(createHash("sha256").update(source).digest("hex")!==cases.sourceSha256)throw Error("unsupported source or stale snapshot");
 if(!/^(?:\d+\.\d*|\d*\.\d+)(?:[Ee][+-]?\d+)?$/.test(value)||!Number.isFinite(Number(value))||Number(value)<=0)throw Error("invalid positive finite depth");
 const record="#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,3.);",start=source.indexOf(record);
 if(start<0||source.indexOf(record,start+1)>=0)throw Error("unexpected source span");
 const offset=start+record.lastIndexOf("3.");return source.slice(0,offset)+value+source.slice(offset+2);
}

export const fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc");
export const original=()=>readFileSync(fixture,"utf8");
