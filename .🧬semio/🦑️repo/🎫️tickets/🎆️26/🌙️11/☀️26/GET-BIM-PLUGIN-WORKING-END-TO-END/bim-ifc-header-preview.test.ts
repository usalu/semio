import { expect,test } from "bun:test";
import Ajv from "ajv";
import { parseExpression } from "@babel/parser";
import schema from "../../../../../../../✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🏗️ifc/📰️header-preview/🔣️.schema.json" with { type: "json" };
import { openSync,readSync,closeSync,readFileSync } from "node:fs";
import { join } from "node:path";
import { IFC_FILE_PREVIEW_HEAD_BYTES_V1, IFC_FILE_PREVIEW_PROVIDER_V1, ifcPickedFilePreviewOfV1, readIfcHeaderPreviewV1 } from "../../../../../../../✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🏗️ifc/📰️header-preview/🟦️.ts";
import { S_FORMAT_CATALOG_V1 } from "../../../../../../../✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🟦️.ts";
import { inspectPickedFilePreviewV1,PICKED_FILE_SNIFF_BYTES_V1,readPickedFileHeadV1,routePickedFileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts";
import vectors from "./bim-ifc-header-preview.vectors.json";

const validate=new Ajv({strict:false}).compile(schema);
const bytes=(text:string)=>new TextEncoder().encode(text);

for(const {name,head,expected} of vectors)test("IFC header preview "+name,()=>{
  const actual=readIfcHeaderPreviewV1(bytes(head));
  expect(actual).toEqual(expected);
  if(actual!==null)expect(validate(actual)).toBe(true);
});

test("IFC header preview stops at the byte ceiling and exposes localized visible fields",()=>{
  expect(readIfcHeaderPreviewV1(new Uint8Array(IFC_FILE_PREVIEW_HEAD_BYTES_V1+1))).toBeNull();
  const first=vectors[0]!;
  const rows=IFC_FILE_PREVIEW_PROVIDER_V1.inspect(bytes(first.head));
  expect(rows?.map(({id,label,value})=>[id,label.en,label.de,value])).toEqual([
    ["schema","IFC schema","IFC-Schema","IFC4"],
    ["name","Model name","Modellname","L'Atelier (east);.ifc"],
    ["timestamp","Export timestamp","Exportzeitpunkt","2026-12-30T08:30:00"],
    ["originating-system","Originating software","Erstellungssoftware","Semio (BIM);"],
  ]);
});

function independentlyReadFixtureHeader(text:string) {
  const part=(name:string)=>{
    const line=text.split(/\r?\n/u).find(row=>row.startsWith(name+"("));
    if(line===undefined||!line.endsWith(");"))throw Error("Fixture record missing");
    const fields=line.slice(name.length,-1).replace(/'(?:[^']|'')*'|[()]/gu,token=>{
      if(token==="(")return "[";
      if(token===")")return "]";
      return JSON.stringify(token.slice(1,-1).replaceAll("''","'"));
    });
    const parsed=parseExpression(fields);
    if(parsed.type!=="ArrayExpression")throw Error("Fixture record is not a tuple");
    return parsed.elements;
  };
  const names=part("FILE_NAME"),schemas=part("FILE_SCHEMA")[0];
  const textOf=(node:typeof names[number])=>{
    if(node?.type!=="StringLiteral")throw Error("Fixture header value is not a string");
    return node.value.trim();
  };
  if(schemas?.type!=="ArrayExpression")throw Error("Fixture schema list is missing");
  return {schemas:schemas.elements.map(textOf),name:textOf(names[0]??null),timestamp:textOf(names[1]??null),originatingSystem:textOf(names[5]??null)};
}

const fixtures="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures";
for(const [path,schema,name] of [
  ["🏢️ifc4/🏠️house/🏠️house.ifc","IFC4","IFC House.ifc"],
  ["🏗️ifc/🏠️house/🏠️house.ifc","IFC2X3","IFC House.ifc"],
  ["🏢️ifc4/🧗️wall-depth/🧗️wall-depth.ifc","IFC4","Attic.ifc"],
] as const)test("IFC header preview reads authored model "+path,()=>{
  const fd=openSync(join(process.cwd(),fixtures,path),"r");
  try{
    const head=new Uint8Array(IFC_FILE_PREVIEW_HEAD_BYTES_V1);
    const count=readSync(fd,head,0,head.length,0);
    const bytes=head.subarray(0,count);
    const expected={schemas:[schema],name,timestamp:"",originatingSystem:"semio BIM"};
    expect(independentlyReadFixtureHeader(new TextDecoder().decode(bytes))).toEqual(expected);
    expect(readIfcHeaderPreviewV1(bytes)).toEqual(expected);
  }finally{closeSync(fd);}
});

test("BIM preview covers the exact published plain IFC catalog revisions",()=>{
  const claims=JSON.parse(readFileSync("✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🤖️generated/stdio-format-claims.json","utf8"));
  const format=claims.formats.find((row:{extensions:string[]})=>row.extensions.includes(".ifc"));
  expect(format.revisions).toHaveLength(3);
  for(const {kindId} of format.revisions)expect(ifcPickedFilePreviewOfV1(kindId)).toBe(IFC_FILE_PREVIEW_PROVIDER_V1);
  expect(ifcPickedFilePreviewOfV1("s.stdio.ifc.standard.4.representation.archive")).toBeUndefined();
});

test("preview decoding is independent of invalid bytes in the DATA section",()=>{
  const header=bytes("ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('Z\u00FCrich.ifc','',(''),(''),'','Cad','');FILE_SCHEMA(('IFC4'));ENDSEC;DATA;");
  const partlyBinary=new Uint8Array(header.length+1);partlyBinary.set(header);partlyBinary[header.length]=0xff;
  const expected={schemas:["IFC4"],name:"Z\u00FCrich.ifc",timestamp:"",originatingSystem:"Cad"};
  expect(readIfcHeaderPreviewV1(header)).toEqual(expected);
  expect(readIfcHeaderPreviewV1(partlyBinary)).toEqual(expected);
});

test("preview accepts a UTF-8 BOM without including it in the first header statement",()=>{
  const item=vectors[0]!,raw=bytes(item.head);
  const wrapped=new Uint8Array(raw.length+3);wrapped.set([0xef,0xbb,0xbf]);wrapped.set(raw,3);
  expect(readIfcHeaderPreviewV1(wrapped)).toEqual(item.expected);
});

test("preview shares Part 21 alphabet shifts and literal escape decoding",()=>{
  const header="ISO-10303-21;HEADER;FILE_DESCRIPTION((''),'2;1');FILE_NAME('M\\S\\Dx\\\\Archive.ifc','',(''),(''),'','','');FILE_SCHEMA(('IFC4'));ENDSEC;DATA;";
  expect(readIfcHeaderPreviewV1(bytes(header))?.name).toBe("MÄx\\Archive.ifc");
});

test("the published IFC route reuses the actual IFC2X3 and IFC4 fixture probe",async()=>{
  for(const [fixture,expected] of [
    ["🏗️ifc/🏠️house/🏠️house.ifc","IFC2X3"],
    ["🏢️ifc4/🏠️house/🏠️house.ifc","IFC4"],
    ["🏢️ifc4/🧗️wall-depth/🧗️wall-depth.ifc","IFC4"],
  ] as const){
    const file=Bun.file(join(process.cwd(),fixtures,fixture));
    const signal=new AbortController().signal,reads:number[]=[];
    const source={slice(start?:number,end?:number){reads.push(end??0);return file.slice(start,end);}};
    let retained:Uint8Array|undefined;
    const route=await routePickedFileV1(S_FORMAT_CATALOG_V1,{name:"model.ifc"},async bound=>{
      retained=await readPickedFileHeadV1(source,bound,signal);
      return retained;
    });
    if(route.kind!=="routed"||!route.kindId||!retained)throw Error("Published IFC format did not route");
    const provider=ifcPickedFilePreviewOfV1(route.kindId);
    if(!provider)throw Error("Routed IFC fixture lacks a preview provider");
    const rows=await inspectPickedFilePreviewV1(source,provider,signal,{bytes:retained,totalBytes:file.size});
    expect(rows?.find(row=>row.id==="schema")?.value).toBe(expected);
    expect(reads).toEqual([PICKED_FILE_SNIFF_BYTES_V1]);
  }
});
