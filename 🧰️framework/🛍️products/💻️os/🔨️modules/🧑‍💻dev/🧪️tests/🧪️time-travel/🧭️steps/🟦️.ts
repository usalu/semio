/** 🧭️ Assigns distinct report numbers to the scenario, universal journey and console digest. */
export function timeTravelStepPlanV1(order:readonly number[]):readonly Readonly<{number:number;kind:"scenario"|"universal"|"console"}>[]{
 if(order.some(number=>!Number.isSafeInteger(number)||number<1)||new Set(order).size!==order.length)throw Error("Distinct positive scenario step numbers required");
 const used=new Set(order),choose=(preferred:number)=>{let number=preferred;if(used.has(number)){number=25;while(used.has(number))number++;}used.add(number);return number;};
 return [...order.map(number=>({number,kind:"scenario" as const})),{number:choose(24),kind:"universal" as const},{number:choose(9),kind:"console" as const}];
}
