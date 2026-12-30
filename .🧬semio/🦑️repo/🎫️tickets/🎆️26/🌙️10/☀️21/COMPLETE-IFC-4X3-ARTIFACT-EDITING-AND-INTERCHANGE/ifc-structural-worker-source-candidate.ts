/** 📐 Evaluates a bounded Boolean on one privately parsed source; this witness is not transferable authority. */
export async function parseOwnedGeometrySource(source:string,control:IfcIoControl={}){
 const {snapshot,coordinates}=await parseIfcCoordinatesInternal(source,control,true);
 const safeLists=new Map<bigint,boolean>();
 const consistent=function*(id:bigint,rows:string[][]):Generator<void,boolean,void>{const cached=safeLists.get(id);if(cached!==undefined)return cached;const seen=new Map<string,string>();let safe=true;for(const row of rows){yield;const decimals:string[]=[];for(const raw of row){yield;const m=/^([+-]?)([0-9]+)\.([0-9]*)(?:[Ee]([+-]?[0-9]+))?$/.exec(raw);if(!m){safe=false;break;}let n=(m[1]==="-"?-1n:1n)*BigInt(m[2]!+m[3]!),e=Number(m[4]??0)-m[3]!.length;if(!Number.isSafeInteger(e)||Math.abs(e)>64){safe=false;break;}if(n===0n)e=0;else while(n%10n===0n){n/=10n;e++;}decimals.push(n.toString()+"e"+e);}if(!safe)break;const rounded=row.map(Number).join(','),exact=decimals.join(',');const previous=seen.get(rounded);if(previous!==undefined&&previous!==exact){safe=false;break;}seen.set(rounded,exact);}safeLists.set(id,safe);return safe;};
 const collinear=function*(id:bigint,ordinals:readonly number[]):Generator<void,boolean|undefined,void>{
 if(typeof id!=="bigint"||!Array.isArray(ordinals)||ordinals.length!==3||ordinals.some(x=>!Number.isSafeInteger(x)||x<0))return;const rows=coordinates.get(id);if(!rows||!(yield* consistent(id,rows)))return;const points=ordinals.map(i=>rows[i]);if(points.some(p=>!p||p.length!==3))return;
 const values:{n:bigint;e:number}[]=[];for(const raw of points.flat()){yield;const match=/^([+-]?)([0-9]+)\.([0-9]*)(?:[Ee]([+-]?[0-9]+))?$/.exec(raw!);if(!match)return;const e=Number(match[4]??0)-match[3]!.length;if(!Number.isSafeInteger(e)||Math.abs(e)>64)return;values.push({n:(match[1]==="-"?-1n:1n)*BigInt(match[2]!+match[3]!),e});}
 const e=Math.min(...values.map(v=>v.e)),p=values.map(v=>v.n*10n**BigInt(v.e-e)),u=[p[3]!-p[0]!,p[4]!-p[1]!,p[5]!-p[2]!],v=[p[6]!-p[0]!,p[7]!-p[1]!,p[8]!-p[2]!];
 return u[1]!*v[2]!-u[2]!*v[1]===0n&&u[2]!*v[0]!-u[0]!*v[2]===0n&&u[0]!*v[1]!-u[1]!*v[0]===0n;
 };return {snapshot,collinear,hasCoordinates:(id:bigint)=>coordinates.has(id)};
}
