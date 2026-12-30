/** 📐 Evaluates a bounded Boolean on one privately parsed source; this witness is not transferable authority. */
export async function evaluateOwnedCoordinateBoolean(source:string,id:bigint,ordinals:readonly number[],control:IfcIoControl={}):Promise<boolean|undefined>{
 if(typeof source!=="string"||typeof id!=="bigint"||!Array.isArray(ordinals)||ordinals.length!==3||ordinals.some(x=>!Number.isSafeInteger(x)||x<0))return;
 const {snapshot,coordinates}=await parseIfcCoordinatesInternal(source,control,true);const entity=snapshot.entities.find(e=>e.id===id);if(!entity||entity.name!=="IFCCARTESIANPOINTLIST3D"||entity.complex?.length)return;
 const rows=coordinates.get(id);if(!rows)return;const points=ordinals.map(i=>rows[i]);if(points.some(p=>!p||p.length!==3))return;
 const values:{n:bigint;e:number}[]=[];for(const raw of points.flat()){const match=/^([+-]?)([0-9]+)\.([0-9]*)(?:[Ee]([+-]?[0-9]+))?$/.exec(raw!);if(!match)return;const e=Number(match[4]??0)-match[3]!.length;if(!Number.isSafeInteger(e)||Math.abs(e)>64)return;values.push({n:(match[1]==="-"?-1n:1n)*BigInt(match[2]!+match[3]!),e});}
 const e=Math.min(...values.map(v=>v.e)),p=values.map(v=>v.n*10n**BigInt(v.e-e)),u=[p[3]!-p[0]!,p[4]!-p[1]!,p[5]!-p[2]!],v=[p[6]!-p[0]!,p[7]!-p[1]!,p[8]!-p[2]!];
 return u[1]!*v[2]!-u[2]!*v[1]===0n&&u[2]!*v[0]!-u[0]!*v[2]===0n&&u[0]!*v[1]!-u[1]!*v[0]===0n;
}
