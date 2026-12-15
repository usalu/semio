/** 🟰️ Contract: rows that failed their check in the memo of an owner are not checked a second time in a checkpoint that holds the same rows, and a checkpoint with other rows is still checked; the rows of a list equal the rows of another when kind, path and fact are equal one by one.
 * @see ../../🟦️.ts `observeOwnerFactsMemoizedV1`, `sameObservationRowsV1` */
import {expect,test} from "bun:test";
import {observeOwnerFactsMemoizedV1,sameObservationRowsV1} from "../../🟦️.ts";

const row=(path:string,fact="1")=>({kind:"file",path,fact});
const rows=(...paths:string[])=>paths.map(path=>row(path));
const observation=(observed:readonly unknown[])=>({captureObservedSourceInputsV1:async(compute:()=>Promise<unknown>)=>({value:await compute(),observations:observed}),retainObservedRowsV1:()=>undefined}) as never;

test("rows are the same when kind, path and fact are the same one by one",()=>{
 expect(sameObservationRowsV1(rows("a","b"),rows("a","b"))).toBe(true);
 const shared=rows("a");expect(sameObservationRowsV1(shared,shared)).toBe(true);
 expect(sameObservationRowsV1(rows("a","b"),rows("a"))).toBe(false);
 expect(sameObservationRowsV1(rows("a","b"),rows("a","c"))).toBe(false);
 expect(sameObservationRowsV1([row("a","1")],[row("a","2")])).toBe(false);
 expect(sameObservationRowsV1([],[])).toBe(true);
});

const run=async(checkpoint:readonly unknown[]|undefined)=>{
 const key="scope\0"+Math.random(),stored=rows("a","b"),checked:number[]=[],stale:string[]=[];
 const ask=(recover?:()=>Promise<{facts:unknown;rows:readonly unknown[]}|undefined>)=>observeOwnerFactsMemoizedV1({key,observation:observation(stored),hold:async candidate=>{checked.push(candidate.length);return false;},observe:async()=>({derived:true}),recover,stale:async(_rows,source)=>{stale.push(source);}});
 await ask();
 checked.length=0;stale.length=0;
 await ask(checkpoint===undefined?undefined:async()=>({facts:{derived:true},rows:checkpoint}));
 return {checked,stale};
};

test("a checkpoint that holds the rows of the failed memo is not checked and not reported again",async()=>{
 expect(await run(rows("a","b"))).toEqual({checked:[2],stale:["memo"]});
});

test("a checkpoint with other rows is checked and reported as before",async()=>{
 expect(await run(rows("a","c"))).toEqual({checked:[2,2],stale:["memo","checkpoint"]});
});

test("without a checkpoint only the memo is checked",async()=>{
 expect(await run(undefined)).toEqual({checked:[2],stale:["memo"]});
});
