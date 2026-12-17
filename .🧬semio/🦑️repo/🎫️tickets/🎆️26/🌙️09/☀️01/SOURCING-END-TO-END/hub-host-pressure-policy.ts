export function eligibleHostPressureV1(expected:boolean,enabled:boolean,free:number,hard:number):boolean{
 return expected&&enabled&&Number.isSafeInteger(free)&&free>=0&&Number.isSafeInteger(hard)&&hard>0&&free<hard;
}
