import policy from "../../🔣️.json" with {type:"json"};

/** ⏳️ The grace rule of the remote run of a test file, as the policy declares it.
 * @see ../../🧬️schema/🔣️.json */
export type TestFileRemoteGraceRuleV1=Readonly<typeof policy["remoteGrace"]>;

/** ⏳️ How long a file waits for its remote run before this machine runs it too: `baseMs` plus the expected duration (the measured local duration, `unknownExpectedMs` when none is known) times the factor, kept between `floorMs` and `ceilingMs`. Pure, so every language implements the same table (`🧪️tests/🌐️remote/⏳️grace/🔣️.json`). */
export function testFileRemoteGraceMsV1(expectedMs:number|undefined,rule:TestFileRemoteGraceRuleV1=policy.remoteGrace):number{
 const expected=expectedMs!==undefined&&Number.isFinite(expectedMs)&&expectedMs>0?expectedMs:rule.unknownExpectedMs;
 return Math.min(rule.ceilingMs,Math.max(rule.floorMs,Math.round(rule.baseMs+expected*rule.factorBasisPoints/10000)));
}

/** ⌛️ What a wait for a promise within a bound found: its value, or that the bound passed first (`pending`); a rejection passes through. The timer is cleared on every way out. */
export type TestFileSettledV1<T>=Readonly<{pending:false;value:T}>|Readonly<{pending:true}>;

/** ⌛️ Waits for `work` for at most `milliseconds`; `work` is never cancelled, the caller decides what a pending answer means. */
export async function testFileSettleWithinV1<T>(work:Promise<T>,milliseconds:number):Promise<TestFileSettledV1<T>>{
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{
  return await Promise.race([work.then((value):TestFileSettledV1<T>=>({pending:false,value})),new Promise<TestFileSettledV1<T>>(resolve=>{timer=setTimeout(()=>{resolve({pending:true});},milliseconds);})]);
 }finally{if(timer!==undefined)clearTimeout(timer);}
}
