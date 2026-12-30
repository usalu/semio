import {parseCountNumber} from "./count_number.ts";
/** 📏 Validate a bounded exact signed IFC4 length REAL. */
export function parseSignedLength(input:string):string{const value=parseCountNumber(input);if(value.kind!=="real")throw Error("ifc.length.real");if(value.coefficient!=="0"&&Number(value.token)===0)throw Error("ifc.length.underflow");return value.token}
