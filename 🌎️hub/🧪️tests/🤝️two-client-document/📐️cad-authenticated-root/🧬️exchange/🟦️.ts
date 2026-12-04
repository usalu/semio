/** 🔐️ The foreign author is refused and the original author retains the one-use plan. */
export function cadForeignExchangeRefusedV1(foreignStatus:number,ownerStatus:number):boolean{
 return foreignStatus===401&&ownerStatus===200;
}
