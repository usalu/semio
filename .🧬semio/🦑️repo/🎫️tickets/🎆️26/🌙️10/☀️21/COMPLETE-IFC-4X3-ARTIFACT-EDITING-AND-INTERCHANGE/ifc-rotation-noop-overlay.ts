export function source(input:string):string {
 const before=`  if (!current || source?.edition !== "IFC4X3_ADD2" || !target || !Number.isFinite(degrees) || degrees % 360 === 0) return;`;
 const after=`  if (!current || source?.edition !== "IFC4X3_ADD2" || !target || !Number.isFinite(degrees)) return;
  if (degrees % 360 === 0) { rotationDegrees.value = ""; reconcileUnloadProtection(); return; }`;
 if(input.split(before).length!==2)throw Error("rotation no-op anchor");
 return input.replace(before,()=>after);
}
