/** 🧭 Admits finite, bounded horizontal yaw using the preview's axis normalization. */
function replace(source: string, before: string, after: string): string {
 if(source.split(before).length!==2)throw Error("column.yaw-seam: "+before);
 return source.replace(before,after);
}
export function applyColumnYaw(source: string): string {
 source=replace(source,'import { declaredField, entityValues } from "./model-fields.ts";','import { declaredField, entityValues } from "./model-fields.ts";\nimport { ifcNormalizeDirection } from "../🚪️io/geometry.ts";');
 source=replace(source,'    return !!zv && !!xv && zv[0] === 0 && zv[1] === 0 && zv[2] === 1 && xv[2] === 0 && ((Math.abs(xv[0]!) === 1 && xv[1] === 0) || (Math.abs(xv[1]!) === 1 && xv[0] === 0));',`    if (!zv || !xv || zv[0] !== 0 || zv[1] !== 0 || zv[2] !== 1 || xv[2] !== 0) return false;
    const scale = Math.max(Math.abs(xv[0]!), Math.abs(xv[1]!));
    if (!Number.isFinite(scale) || scale < 1e-100 || scale > 1e100) return false;
    const normalized = ifcNormalizeDirection([xv[0]!, xv[1]!, 0]);
    return normalized.every(Number.isFinite) && normalized[2] === 0;`);
 return source;
}
