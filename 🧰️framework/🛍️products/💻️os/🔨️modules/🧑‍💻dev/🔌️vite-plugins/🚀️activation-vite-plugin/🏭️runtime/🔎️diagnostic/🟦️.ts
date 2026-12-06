type Detail={path:string;name:string;message:string;code?:string};
const bounded=(value:unknown,max:number):string=>typeof value==="string"?value.replace(/[\u0000-\u001f\u007f]/g," " ).slice(0,max):"";
/** 🔎️ Retains only bounded error fields and cause and aggregate child roles for server-local activation diagnostics. */
export function activationFailureDetailsV1(error:unknown):Detail[]{
 const result:Detail[]=[],seen=new Set<Error>();
 const visit=(value:unknown,path:string,depth:number):void=>{
  if(!(value instanceof Error)||seen.has(value)||result.length>=16||depth>4)return;
  seen.add(value);
  try{const name=bounded(value.name,80),message=bounded(value.message,240),code=bounded((value as NodeJS.ErrnoException).code,40);result.push({path,name,message,...code?{code}:{}});visit(value.cause,`${path}.cause`,depth+1);if(value instanceof AggregateError&&Array.isArray(value.errors))for(let i=0;i<Math.min(value.errors.length,16)&&result.length<16;i++)visit(value.errors[i],`${path}.${i}`,depth+1);}catch{}
 };
 visit(error,"error",0);return result;
}
