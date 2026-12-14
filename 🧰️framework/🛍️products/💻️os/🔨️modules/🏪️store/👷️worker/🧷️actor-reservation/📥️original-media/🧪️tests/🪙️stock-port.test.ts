import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { KernelOriginalBootstrapStock, RootOriginalBootstrapOwner } from "@semio-tech/framework-actor/retained-turn/bootstrap";
import { attachStockRoot, attachStockWorker } from "../🪙️stock-port/🟦️.ts";

test("the Worker draws and closes the same finite parent stock through its owned port", async () => {
  const grant = { maximumItems: 2, maximumCopyBytes: 16, maximumCapacityBytes: 16, maximumReleaseBytes: 16, maximumDepth: 2 };
  const resources = { grant, fuel: 2, maximumElapsedUs: 100n };
  const stock = new KernelOriginalBootstrapStock({ stock: resources, operation: resources });
  const { port1, port2 } = new MessageChannel();
  const observed: string[] = []; port1.addEventListener("message", e => observed.push("request:" + String(e.data?.command) + ":" + String(e.data?.request) + ":" + typeof e.data?.request)); port2.addEventListener("message", e => observed.push("result:" + String(e.data?.accepted))); port2.addEventListener("messageerror", () => observed.push("messageerror"));
  const root = attachStockRoot(new RootOriginalBootstrapOwner(stock), port1);
  const worker = attachStockWorker(port2);
  const deadline = <T>(label: string, value: Promise<T>) => Promise.race([value, new Promise<never>((_, reject) => setTimeout(() => reject(Error(label + " " + observed.join(","))), 2000))]);
  const admission = await deadline("admit timeout", worker.admit()); expect(root.heldAdmissions).toBe(1);
  await new Promise(resolve => setTimeout(resolve, 0));
  await expect(deadline("second timeout", worker.admit())).rejects.toThrow("kernel-resource-denied");
  const db = new Database(":memory:"); try { expect(db.query("SELECT ? - ? AS remaining").get(16, admission.grant.maximumCapacityBytes)).toEqual({ remaining: stock.retainedRemaining.maximumCapacityBytes }); } finally { db.close(); }
  await new Promise(resolve => setTimeout(resolve, 0));
  await expect(deadline("refusal timeout", worker.returnClosed(admission, false))).rejects.toThrow("source-held");
  await new Promise(resolve => setTimeout(resolve, 0));
  await deadline("close timeout", worker.returnClosed(admission, true)); expect(root.heldAdmissions).toBe(0);
  port1.close(); port2.close();
});
