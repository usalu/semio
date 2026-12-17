/** 📏️ Sizes a component lane from its admitted write forecast and the driver's remaining-space floor. */
export function componentLaneMinimumV1(forecast:number,reserve:number,minimum?:number):number|undefined{
 if(!Number.isSafeInteger(forecast)||forecast<0||!Number.isSafeInteger(reserve)||reserve<0||minimum!==undefined&&(!Number.isSafeInteger(minimum)||minimum<=0)||forecast>Number.MAX_SAFE_INTEGER-reserve)throw Error("Bounded component lane runway required");
 const bytes=Math.max(minimum??0,forecast>0?forecast+reserve:0);return bytes||undefined;
}
