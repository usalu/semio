/** 🧭 Permits retry only after the actual earlier Cargo child has completed successfully. */
export function md2DecisionV1(state:string,code:number|null|undefined){return state==="running"?"wait":state==="finished"&&code===0?"retry":"stop"}
