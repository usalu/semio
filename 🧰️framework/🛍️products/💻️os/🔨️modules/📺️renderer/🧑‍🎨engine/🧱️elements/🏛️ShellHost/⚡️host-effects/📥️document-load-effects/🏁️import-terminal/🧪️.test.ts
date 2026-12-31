import { expect, test } from "bun:test";
import { awaitImportTerminalV1 } from "./🟦️.ts";
import corpus from "./🧫️.json";
const setup = () => {
 let terminal = (_: { operation: bigint; lane: "terminal" | "fault" }) => {}, completion = (_: { operation: bigint; fault?: { code: string } }) => {};
 const controller = new AbortController(); let disposed = 0;
 return { controller, fireTerminal: (operation: bigint, lane: "terminal" | "fault") => terminal({operation,lane}), fireCompletion: (operation: bigint, fault?: {code:string}) => completion({operation,fault}), get disposed(){return disposed}, run: (dispatch: (admit: (id: bigint | undefined) => void) => Promise<void>, timeoutMs=50) => awaitImportTerminalV1({ signal: controller.signal, current: () => true, subscribeTerminal: listener => { terminal=listener; return () => {disposed++}; }, subscribeCompletion: listener => { completion=listener; return () => {disposed++}; }, dispatch, timeoutMs }) };
};
test("fixture requires matching completion and acknowledged terminal", async () => {
 for (const row of corpus.cases) { const f=setup(); const promise=f.run(async admit => { admit(64n); if(row.completion!==null) f.fireCompletion(BigInt(row.completion),row.kind==="fault"?{code:"stale"}:undefined); if(row.terminal!==null) f.fireTerminal(BigInt(row.terminal),row.kind as "terminal" | "fault"); });
  if(row.outcome==="pending") await expect(promise).rejects.toThrow("timeout"); else { const result=await promise; expect(result?.fault?.code ?? null).toBe(row.outcome==="fault"?"stale":null); } expect(f.disposed).toBe(2);
 }
});
test("abort and missing invocation stop the sequence", async () => { const f=setup(); const p=f.run(async admit=>{admit(64n)}); f.controller.abort(new Error("cancelled")); await expect(p).rejects.toThrow("cancelled"); expect(f.disposed).toBe(2); const g=setup(); await expect(g.run(async()=>{})).rejects.toThrow("missing-admission"); });
test("intermediate chunk returns only after explicit no-operation response", async()=>{const f=setup(); expect(await f.run(async admit=>admit(undefined))).toBeUndefined(); expect(f.disposed).toBe(2)});
