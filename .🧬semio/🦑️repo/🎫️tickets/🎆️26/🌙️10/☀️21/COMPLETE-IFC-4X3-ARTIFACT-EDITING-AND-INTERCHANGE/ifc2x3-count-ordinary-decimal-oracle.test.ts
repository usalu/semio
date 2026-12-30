import { expect,test } from "bun:test";
import Decimal from "decimal.js";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const {parseCountNumber}=await import(pathToFileURL(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/count_number.ts")).href);
const AbsoluteDecimal=Decimal.clone({precision:140});

test("native IFC2x3 Count preserves exact admitted source magnitude and spelling class",()=>{
  const sources=[
    "0","-000","+000031","000000000000000000004","9999999999999999999999999999999999999999999999999",
    "0.","-0.","+0.0000e-99","-000.0000E+13","9.999999999999999999999999999999999999999","1.0E-4096","1.E-324",
  ];
  for(const sign of ["","-","+"])for(const coefficient of ["0","000007","10501","9007199254740993","1801439850948198412345"]){
    for(const fraction of ["","001","00500","100000000000000001"])for(const exponent of [-41,-8,0,9,40]){
      sources.push(sign+coefficient+"."+fraction+"E"+exponent);
    }
  }
  for(const source of sources){
    const parsed=parseCountNumber(source),decimal=new AbsoluteDecimal(source);
    expect(parsed.kind).toBe(source.includes(".")?"real":"integer");
    expect(new AbsoluteDecimal(parsed.token).eq(decimal)).toBe(true);
    expect(parseCountNumber(parsed.token)).toEqual(parsed);
    if(parsed.kind==="real"&&decimal.isZero())expect(parsed.negative).toBe(decimal.isNegative());
  }
  for(const source of ["","1E2","1.2.3","1/2","3\n","±3"," 5","+","3,2","1.E309","0.E4097","1.1E-4096","9".repeat(129)]){
    expect(()=>parseCountNumber(source)).toThrow();
  }
});
