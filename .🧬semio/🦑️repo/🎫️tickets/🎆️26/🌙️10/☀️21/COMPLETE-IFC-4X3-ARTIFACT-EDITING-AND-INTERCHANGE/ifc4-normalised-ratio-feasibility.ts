import {resolve} from "node:path";
const {parseCountNumber}=await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/count_number.ts"));
/** 📏 Validate the bounded exact decimal domain of an IFC4 normalised ratio. */
export function inspectRatio(input:string){const value=parseCountNumber(input);if(value.kind!=="real")throw Error("ratio.real");const zero=value.coefficient==="0",magnitude=value.coefficient.length+value.exponent,inRange=zero||!value.negative&&(magnitude<1||magnitude===1&&value.coefficient==="1");if(!inRange)throw Error("ratio.range");if(!zero&&Number(value.token)===0)throw Error("ratio.underflow");return value.token}
