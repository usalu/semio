import {parseCountNumber} from "./count_number.ts";
/** 📏 Validate a bounded exact signed IFC4 measure REAL. */
export function parseSignedReal(input:string):string{const value=parseCountNumber(input);if(value.kind!=="real")throw Error("ifc.measure.real");if(value.coefficient!=="0"&&Number(value.token)===0)throw Error("ifc.measure.underflow");return value.token}
