/** 🪟️ Selects only a focused window declared by the exact target owner. */
export function selectCommandWindowV1(focus:string|null|undefined,owner:string|null,target:string|null,windows:readonly string[]):string|undefined{
 return focus && owner===target && windows.includes(focus) ? focus : undefined;
}
