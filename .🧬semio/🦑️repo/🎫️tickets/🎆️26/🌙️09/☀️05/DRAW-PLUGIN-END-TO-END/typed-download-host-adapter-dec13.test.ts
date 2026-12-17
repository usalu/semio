import { describe, expect, test } from "bun:test";
import { drainTypedDownload, typedDownloadPortFromFundedCalls, TypedDownloadRetirementOwner, type TypedDownloadPort, type TypedDownloadOrigin } from "./🟦️.ts";
const token: TypedDownloadOrigin = { receiver: 7, operation: 18446744073709551615n, generation: 9007199254740993n, sequence: 9, attempt: 2 };
const sink = (write = async (_chunk: Uint8Array) => {}) => ({ write, close: async () => {}, abort: async (_reason: unknown) => {} });
describe("typed download exact custody", () => {
  test("initial abort retains the complete token and pending custody survives retry", async () => {
    const received: TypedDownloadOrigin[] = [], owner = new TypedDownloadRetirementOwner(), abort = new AbortController(); abort.abort("stop");
    let status: "pending" | "accepted" = "pending";
    const port: TypedDownloadPort = { drive: async () => {}, read: async () => { throw Error("unexpected read"); }, retire: async origin => { received.push(origin); return status; } };
    await expect(drainTypedDownload("a", "x", "identity", token, port, owner, { signal: abort.signal })).rejects.toBe("stop");
    expect(received).toEqual([token]); expect(owner.size).toBe(1); status = "accepted"; await owner.retry(); expect(owner.size).toBe(0); expect(received).toEqual([token, token]);
  });
  test("partial write failure transfers only its original token and preserves the primary error", async () => {
    const received: TypedDownloadOrigin[] = [], owner = new TypedDownloadRetirementOwner(), failure = Error("write");
    const port: TypedDownloadPort = { drive: async () => {}, read: async () => ({ tag: "chunk", val: new Uint8Array([1]) }), retire: async origin => { received.push(origin); return "accepted"; } };
    await expect(drainTypedDownload("a", "x", "identity", token, port, owner, { sinkFactory: async () => ({ ...sink(async () => { throw failure; }), abort: async () => { throw Error("abort"); } }) })).rejects.toBe(failure);
    expect(received).toEqual([token]); expect(owner.size).toBe(0);
  });
  test("terminal EOF and successful independent operation never retire", async () => {
    const owner = new TypedDownloadRetirementOwner(), retired: TypedDownloadOrigin[] = [], reads: TypedDownloadOrigin[] = []; let n = 0;
    const port: TypedDownloadPort = { drive: async () => {}, read: async origin => { reads.push(origin); return ++n === 1 ? { tag: "chunk", val: new Uint8Array([1]) } : { tag: "complete" }; }, retire: async origin => { retired.push(origin); return "accepted"; } };
    const other = { ...token, operation: 44n }; await drainTypedDownload("a", "x", "identity", other, port, owner, { sinkFactory: async () => sink() });
    expect(reads).toEqual([other, other]); expect(retired).toEqual([]); expect(owner.size).toBe(0);
  });
  test("sink open failure and read failure retain for same port; unknown is terminal", async () => {
    const owner = new TypedDownloadRetirementOwner(); let count = 0;
    const port: TypedDownloadPort = { drive: async () => {}, read: async () => { throw Error("read"); }, retire: async () => { count++; return "unknown"; } };
    await expect(drainTypedDownload("a", "x", "identity", token, port, owner, { sinkFactory: async () => { throw Error("open"); } })).rejects.toThrow("open");
    await expect(drainTypedDownload("a", "x", "identity", { ...token, sequence: 10 }, port, owner, { sinkFactory: async () => sink() })).rejects.toThrow("read");
    expect(count).toBe(2); expect(owner.size).toBe(0);
  });
  test("EOF observed before cancellation does not retire", async () => {
    const owner = new TypedDownloadRetirementOwner(), abort = new AbortController(); let count = 0;
    const port: TypedDownloadPort = { drive: async () => {}, read: async () => { abort.abort("late"); return { tag: "complete" }; }, retire: async () => { count++; return "accepted"; } };
    await expect(drainTypedDownload("a", "x", "identity", token, port, owner, { signal: abort.signal, sinkFactory: async () => sink() })).rejects.toBe("late");
    expect(count).toBe(0);
  });
  test("accepted retirement retains failed funded poll without repeating transfer", async () => {
    const owner = new TypedDownloadRetirementOwner(), abort = new AbortController(); abort.abort("stop"); let transfers = 0, polls = 0;
    const port: TypedDownloadPort = { read: async () => ({ tag: "unknown" }), retire: async () => { transfers++; return "accepted"; }, drive: async () => { if (++polls === 1) throw Error("poll"); } };
    await expect(drainTypedDownload("a", "x", "identity", token, port, owner, { signal: abort.signal })).rejects.toBe("stop");
    expect(owner.size).toBe(1); await owner.retry(); expect(owner.size).toBe(0); expect(transfers).toBe(1); expect(polls).toBe(2);
  });
  test("native refusal retains custody and does not accept a misleading outcome", async () => {
    const owner = new TypedDownloadRetirementOwner(), abort = new AbortController(); abort.abort("stop"); let refused = true, polls = 0;
    const port = typedDownloadPortFromFundedCalls({ read: async () => ({ outcome: { tag: "unknown" }, refusal: null }), retire: async () => ({ outcome: "accepted", refusal: refused ? { tag: "budget" } : null }), drive: async () => { polls++; } });
    await expect(drainTypedDownload("a", "x", "identity", token, port, owner, { signal: abort.signal })).rejects.toBe("stop");
    expect(owner.size).toBe(1); expect(polls).toBe(0); refused = false; await owner.retry(); expect(owner.size).toBe(0); expect(polls).toBe(1);
  });
  test("cap and decode errors retire while post-EOF close errors do not", async () => {
    const owner = new TypedDownloadRetirementOwner(); let retires=0, reads=0;
    const port: TypedDownloadPort = { drive: async () => {}, retire: async () => { retires++; return "accepted"; }, read: async () => ({ tag: "chunk", val: new Uint8Array([255]) }) };
    await expect(drainTypedDownload("a", "x", "identity", token, port, owner, { maximumBytes: 0, sinkFactory: async () => sink() })).rejects.toThrow("segmented-download-total-over-cap");
    await expect(drainTypedDownload("a", "x", "base64", token, port, owner, { sinkFactory: async () => sink() })).rejects.toThrow("segmented-download-base64-invalid");
    const completed: TypedDownloadPort = { ...port, read: async () => { reads++; return { tag: "complete" }; } };
    await expect(drainTypedDownload("a", "x", "identity", token, completed, owner, { sinkFactory: async () => ({ ...sink(), close: async () => { throw Error("close"); } }) })).rejects.toThrow("close");
    expect(retires).toBe(2); expect(reads).toBe(1);
  });
  test("independent actor ports retain equal tokens separately", async () => {
    const owner = new TypedDownloadRetirementOwner(), abort = new AbortController(); abort.abort("stop"); let one=0, two=0;
    const first: TypedDownloadPort = { drive: async () => {}, read: async () => ({ tag: "unknown" }), retire: async () => { one++; return "pending"; } };
    const second: TypedDownloadPort = { drive: async () => {}, read: async () => ({ tag: "unknown" }), retire: async () => { two++; return "pending"; } };
    await expect(drainTypedDownload("a", "x", "identity", token, first, owner, { signal: abort.signal })).rejects.toBe("stop");
    await expect(drainTypedDownload("a", "x", "identity", token, second, owner, { signal: abort.signal })).rejects.toBe("stop");
    expect(owner.size).toBe(2); expect(one).toBe(2); expect(two).toBe(1);
  });
  test("tagged none refusal is accepted, tagged some remains refused", async () => {
    const owner=new TypedDownloadRetirementOwner(), abort=new AbortController(); abort.abort("stop"); let refused=true, polls=0;
    const port=typedDownloadPortFromFundedCalls({read:async()=>({outcome:{tag:"unknown"},refusal:{tag:"none"}}),retire:async()=>({outcome:"accepted",refusal:refused?{tag:"some",val:{}}:{tag:"none"}}),drive:async()=>{polls++;}});
    await expect(drainTypedDownload("a","x","identity",token,port,owner,{signal:abort.signal})).rejects.toBe("stop"); expect(owner.size).toBe(1);refused=false;await owner.retry();expect(owner.size).toBe(0);expect(polls).toBe(1);
  });
  test("lost accepted reply followed by unknown still drives retirement", async () => {
    const owner=new TypedDownloadRetirementOwner(),abort=new AbortController();abort.abort("stop");let calls=0,polls=0;
    const port: TypedDownloadPort={read:async()=>({tag:"unknown"}),retire:async()=>{if(++calls===1)throw Error("reply lost");return "unknown";},drive:async()=>{polls++;}};
    await expect(drainTypedDownload("a","x","identity",token,port,owner,{signal:abort.signal})).rejects.toBe("stop");expect(owner.size).toBe(1);await owner.retry();expect(owner.size).toBe(0);expect(polls).toBe(1);
  });
});
