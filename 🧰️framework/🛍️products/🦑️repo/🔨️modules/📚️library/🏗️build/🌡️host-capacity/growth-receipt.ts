/** 🎟️ Accepts only a valid reservation within the request's explicitly authorized range. */
export function growthReceiptMegabytesV1(requested:number,floor:number|undefined,reserved:number):number|undefined{
 if(!Number.isSafeInteger(requested)||requested<=0||!Number.isSafeInteger(reserved)||reserved<=0||reserved>requested)return undefined;
 const minimum=floor===undefined||floor>=requested?requested:Math.max(1,Math.ceil(floor));
 return Number.isSafeInteger(minimum)&&reserved>=minimum?reserved:undefined;
}
