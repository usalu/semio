/** 🧾️ Classifies a scheduler proof without exposing executable output. */
export function schedulerProofResultV1(expected:string,source:string,probe:Readonly<{status:number|null;stdout:string|null;error?:unknown}>):Readonly<{reason:"ok"|"source-changed"|"timeout"|"execution-failed"|"digest-mismatch";expected:string;observed:string|null;status:number|null}>{
 const status=Number.isInteger(probe.status)&&probe.status!>=0&&probe.status!<=255?probe.status:null,output=typeof probe.stdout==="string"?probe.stdout.trim():"",digest=/^[a-f0-9]{64}$/u.test(output)?output:null;
 if(source!==expected)return{reason:"source-changed",expected,observed:source,status:null};
 return{reason:typeof probe.error==="object"&&probe.error!==null&&"code" in probe.error&&probe.error.code==="ETIMEDOUT"?"timeout":probe.error||status!==0?"execution-failed":digest!==expected?"digest-mismatch":"ok",expected,observed:digest,status};
}
