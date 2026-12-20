/** ✅️ Accepts only a completed, uncancelled and uninvalidated run with passing evidence. */
export function timeTravelAcceptanceStatusV1(run:Readonly<{verdicts:number;failed:number;uncaught:number;hard:number;cancelled:boolean;invalidatedBy:string|null}>):"pass"|"fail"{
 return Number.isInteger(run.verdicts)&&run.verdicts>0&&run.failed===0&&run.uncaught===0&&run.hard===0&&run.cancelled===false&&run.invalidatedBy===null?"pass":"fail";
}
