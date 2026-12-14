import type { OriginalBootstrapOwner } from "@semio-tech/framework-actor/retained-turn/bootstrap";
import { OriginalBootstrapRootPort, RemoteOriginalBootstrapOwner, type OriginalBootstrapRequest, type OriginalBootstrapResponse } from "@semio-tech/framework-actor/retained-turn/bootstrap/port";

/** 🪙️ Connects the one shared original stock to the exact transferred Worker port. */
export function attachStockRoot(owner: OriginalBootstrapOwner, port: MessagePort): OriginalBootstrapRootPort {
  const root = new OriginalBootstrapRootPort(owner, response => port.postMessage(response));
  port.onmessage = event => { if (event.data?.kind === "original-stock-request") void root.receive(event.data as OriginalBootstrapRequest); };
  port.start();
  return root;
}

/** 🎟️ Draws only from the original owner across this Worker port. */
export function attachStockWorker(port: MessagePort): RemoteOriginalBootstrapOwner {
  const worker = new RemoteOriginalBootstrapOwner(request => port.postMessage(request));
  port.onmessage = event => { if (event.data?.kind === "original-stock-result") worker.receiveResponse(event.data as OriginalBootstrapResponse); };
  port.start();
  return worker;
}

let workerStock: RemoteOriginalBootstrapOwner | undefined;

/** 🧷️ Installs the one transferred parent stock port on this Worker lifetime. */
export function installStockWorker(port: MessagePort): void {
  if (workerStock !== undefined) { port.close(); throw new Error("original-stock.already-installed"); }
  workerStock = attachStockWorker(port);
}

/** 🔎️ Requires the stock actually supplied by the Worker parent. */
export function requireStockWorker(): RemoteOriginalBootstrapOwner {
  if (workerStock === undefined) throw new Error("original-stock.unavailable");
  return workerStock;
}
