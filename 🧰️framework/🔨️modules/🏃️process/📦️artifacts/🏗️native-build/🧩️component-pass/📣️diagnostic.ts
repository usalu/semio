/** 📣️ Reports the first compiler error of an attempt while Cargo keeps compiling. */
export function firstFatalCompilerDiagnosticV1(pass:string,write:(line:string)=>void):(value:unknown)=>void{
 let shown=false;
 return value=>{
  if(shown||!value||typeof value!=="object")return;
  const row=value as {reason?:unknown;package_id?:unknown;target?:{name?:unknown};message?:{level?:unknown;message?:unknown;code?:{code?:unknown};spans?:readonly {is_primary?:unknown;file_name?:unknown;line_start?:unknown;column_start?:unknown}[]}};
  if(row.reason!=="compiler-message"||row.message?.level!=="error")return;
  shown=true;
  const clean=(x:unknown)=>(typeof x==="string"?x:typeof x==="number"&&Number.isFinite(x)?String(x):"").replace(/[\x00-\x1f\x7f-\x9f]/gu,"").replace(/\s+/gu," ").trim(),span=Array.isArray(row.message.spans)?row.message.spans.find(x=>x?.is_primary===true):undefined;
  const location=span&&typeof span.file_name==="string"?clean(span.file_name)+":"+clean(span.line_start)+":"+clean(span.column_start):"";
  const unit=clean(row.target?.name)||clean(row.package_id).split("#").at(-1)||"unknown";
  const line=["[native-build] first compiler error:",clean(pass).slice(0,96),unit.slice(0,192),clean(row.message.code?.code).slice(0,32),clean(row.message.message).slice(0,384),location.slice(0,256)].filter(Boolean).join(" ").slice(0,1024);
  try{write(line);}catch{}
 };
}
