import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { KernelOriginalBootstrapStock, RootOriginalBootstrapOwner } from "@semio-tech/framework-actor/retained-turn/bootstrap";
import { PaidTerminalReplay } from "../💼️paid-replay/🟦️.ts";

test("paid custody returns the exact terminal once and releases only for its applied identity", async () => {
 const grant = { maximumItems: 40, maximumCopyBytes: 20_000_000, maximumCapacityBytes: 6_000_000, maximumReleaseBytes: 6_000_000, maximumDepth: 4 };
 const resources = { grant, fuel: 40, maximumElapsedUs: 1_000_000n };
 const stock = new KernelOriginalBootstrapStock({ stock: resources, operation: resources });
 const child = {}; let active: object | null = child;
 const slot = new PaidTerminalReplay(new RootOriginalBootstrapOwner(stock), () => active === child);
 await slot.reserve("terminal-1", child);
 const expected = { mutationCount: 1, hostEffects: [[1, 2]], historyPatches: [[3, 4, 5]] };
 await slot.commit("terminal-1", child, expected); expected.hostEffects[0]![0] = 9;
 expect(await slot.read("terminal-1", child)).toEqual({ mutationCount: 1, hostEffects: [[1, 2]], historyPatches: [[3, 4, 5]] });
 await expect(slot.read("other", child)).rejects.toThrow();
 await expect(slot.settle("other", child)).rejects.toThrow();
 const db = new Database(":memory:"); try { expect(db.query("SELECT ? + ? AS payload").get(2, 3)).toEqual({ payload: 5 }); } finally { db.close(); }
 await slot.settle("terminal-1", child);
 await expect(slot.read("terminal-1", child)).rejects.toThrow();
 expect(stock.liveSources).toBe(0);
 active = null; await expect(slot.reserve("terminal-2", child)).rejects.toThrow();
});

test("insufficient capacity refuses before custody and returns the unused admission", async () => {
 const grant = { maximumItems: 40, maximumCopyBytes: 20_000_000, maximumCapacityBytes: 1, maximumReleaseBytes: 6_000_000, maximumDepth: 4 };
 const resources = { grant, fuel: 40, maximumElapsedUs: 1_000_000n };
 const stock = new KernelOriginalBootstrapStock({ stock: resources, operation: resources });
 const slot = new PaidTerminalReplay(new RootOriginalBootstrapOwner(stock), () => true);
 await expect(slot.reserve("short", {})).rejects.toThrow("stock-refused"); expect(stock.liveSources).toBe(0);
});

test("lost child never releases or redelivers its paid result", async () => {
 const grant = { maximumItems: 40, maximumCopyBytes: 20_000_000, maximumCapacityBytes: 6_000_000, maximumReleaseBytes: 6_000_000, maximumDepth: 4 };
 const resources = { grant, fuel: 40, maximumElapsedUs: 1_000_000n };
 const stock = new KernelOriginalBootstrapStock({ stock: resources, operation: resources });
 const child = {}; let live = true; const slot = new PaidTerminalReplay(new RootOriginalBootstrapOwner(stock), () => live);
 await slot.reserve("terminal", child); await slot.commit("terminal", child, { mutationCount: 1, hostEffects: [], historyPatches: [] });
 live = false; await expect(slot.read("terminal", child)).rejects.toThrow("owner-mismatch"); await expect(slot.settle("terminal", child)).rejects.toThrow("owner-mismatch"); expect(stock.liveSources).toBe(1);
});
