/** 🧭 Mirrors preview placement declaration and paired-axis admission. */
function replace(source: string, before: string, after: string): string {
 if(source.split(before).length!==2)throw Error("column.axis-pair-seam: "+before);
 return source.replace(before,after);
}
export function applyColumnAxisPair(source: string): string {
 source=replace(source,'direction.name !== "IFCDIRECTION" || direction.complex?.length','direction.name !== "IFCDIRECTION" || direction.complex?.length || direction.args.length !== 1');
 source=replace(source,'axis?.name !== "IFCAXIS2PLACEMENT3D" || axis.complex?.length','axis?.name !== "IFCAXIS2PLACEMENT3D" || axis.complex?.length || axis.args.length !== 3');
 source=replace(source,'point?.name !== "IFCCARTESIANPOINT" || point.complex?.length','point?.name !== "IFCCARTESIANPOINT" || point.complex?.length || point.args.length !== 1');
 source=replace(source,'    const zv = z?.kind === "unset" ? [0, 0, 1] : vector(z), xv = x?.kind === "unset" ? [1, 0, 0] : vector(x);','    if ((z?.kind === "unset") !== (x?.kind === "unset")) return false;\n    const zv = z?.kind === "unset" ? [0, 0, 1] : vector(z), xv = x?.kind === "unset" ? [1, 0, 0] : vector(x);');
 source=replace(source,'local?.name !== "IFCLOCALPLACEMENT" || local.complex?.length','local?.name !== "IFCLOCALPLACEMENT" || local.complex?.length || local.args.length !== 2');
 return source;
}
