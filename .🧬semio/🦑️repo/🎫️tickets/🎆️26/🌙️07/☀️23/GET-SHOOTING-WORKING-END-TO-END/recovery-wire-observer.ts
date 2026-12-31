import type { Page } from "playwright";
import {
  BACKBONE_WORKER_WIRE_MAGIC, decodeBackboneWorkerRequest, decodeBackboneWorkerResponse,
} from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";
import {
  documentBackboneAtomicDigestV1, parseDocumentBackboneTransportMessage,
} from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { shootingWorkerFailure } from "./recovery-browser-support.ts";

type Capture = { order: number; kind: "sent" | "received"; bytes: number[] } | { order: number; kind: "loss" };
type Subject = { documentId: string; clientInstanceId: string; order: number };
type Frame = Subject & { kind: "sent"; ids: readonly string[]; digest?: string };
type Notice = Subject & { kind: "group" | "stored"; ids: readonly string[]; digest?: string };
type Opened = Subject & { kind: "opened"; browserKey: string };
export type RecoveryObservation = Frame | Notice | Opened | { order: number; kind: "loss" };

/** 🧾️ Decodes the exact store envelopes outside the application page. */
export function decodeObservation(capture: Capture): RecoveryObservation | undefined {
  if (capture.kind === "loss") return capture;
  const { order } = capture;
  try {
    const bytes = Uint8Array.from(capture.bytes);
    if (capture.kind === "sent") {
      const request = decodeBackboneWorkerRequest(bytes);
      if (request.kind === "open" && request.clientInstanceId !== undefined) {
        const browser = request.bindings?.find(binding => binding.kind === "browser");
        if (browser?.kind === "browser") {
          const { documentId, clientInstanceId } = request;
          return { order, documentId, clientInstanceId, kind: "opened", browserKey: browser.key ?? documentId };
        }
      }
      if (request.kind !== "send" || request.spaceId !== undefined || request.message.kind !== "documentBackbone") return;
      const { documentId, clientInstanceId, message } = request;
      if (clientInstanceId === undefined) return;
      const edit = parseDocumentBackboneTransportMessage(message.message);
      if (edit.kind === "batch") return { order, documentId, clientInstanceId, kind: "sent", ids: edit.envelopes.map(envelope => envelope.mutation_id) };
      const digest = documentBackboneAtomicDigestV1(message.message);
      if (digest) return { order, documentId, clientInstanceId, kind: "sent", ids: [], digest };
      return;
    }
    const response = decodeBackboneWorkerResponse(bytes);
    if (response.kind !== "event" || response.scope !== undefined) return;
    const { documentId, clientInstanceId, event } = response;
    if (event.kind === "documentEditsStored") return { order, documentId, clientInstanceId, kind: "stored", ids: event.ids };
    if (event.kind === "documentEditGroup") return { order, documentId, clientInstanceId, kind: "group", ids: event.ids, digest: event.digest };
  } catch {
    return;
  }
}

/** 🕰️ Identifies a frame with work still unacknowledged at the observed loss. */
export function inFlightAtLoss(observations: readonly RecoveryObservation[], frame: Frame) {
  const loss = observations.find(event => event.kind === "loss" && event.order > frame.order);
  if (!loss) return;
  const matching = observations.filter((event): event is Notice =>
    (event.kind === "group" || event.kind === "stored") && event.documentId === frame.documentId &&
    event.clientInstanceId === frame.clientInstanceId && event.order > frame.order);
  const group = frame.digest === undefined ? undefined : matching.find(event => event.kind === "group" && event.digest === frame.digest);
  const ids = group?.ids ?? frame.ids;
  if (!ids.length) return;
  const storedBefore = new Set(matching.filter(event => event.kind === "stored" && event.order < loss.order).flatMap(event => event.ids));
  const outstanding = ids.filter(id => !storedBefore.has(id));
  if (outstanding.length) return { sent: frame.order, loss: loss.order, outstanding };
}

/** 📡️ Copies selected worker envelopes for the test while forwarding the original calls untouched. */
export async function installWireObserver(page: Page, received: (event: RecoveryObservation) => void) {
  await page.exposeBinding("reportShootingRecoveryWire", (source, capture: Capture) => {
    if (source.frame !== page.mainFrame()) return;
    const observation = decodeObservation(capture);
    if (observation) received(observation);
  });
  await page.addInitScript(({ failure, magic }) => {
    const scope = globalThis as typeof globalThis & {
      reportShootingRecoveryWire: (event: Capture) => Promise<void>;
    };
    const observed = new WeakSet<Worker>();
    let order = 0;
    const report = (event: Capture) => { void scope.reportShootingRecoveryWire(event).catch(() => undefined); };
    const wire = (message: unknown): number[] | undefined => {
      if (!message || typeof message !== "object" || !("wire" in message)) return;
      const bytes = message.wire;
      if (bytes instanceof Uint8Array && bytes[0] === magic && bytes.length <= 262144) return Array.from(bytes);
    };
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function(this: Worker, ...args: [message: unknown, transfer?: Transferable[] | StructuredSerializeOptions]) {
      if (!observed.has(this)) {
        observed.add(this);
        this.addEventListener("message", event => {
          const bytes = wire(event.data);
          if (bytes) report({ order: ++order, kind: "received", bytes });
        });
        this.addEventListener("error", event => {
          if (event.message?.includes(failure)) report({ order: ++order, kind: "loss" });
        });
      }
      const bytes = wire(args[0]);
      Reflect.apply(post, this, args);
      if (bytes) report({ order: ++order, kind: "sent", bytes });
    };
  }, { failure: shootingWorkerFailure, magic: BACKBONE_WORKER_WIRE_MAGIC });
}
