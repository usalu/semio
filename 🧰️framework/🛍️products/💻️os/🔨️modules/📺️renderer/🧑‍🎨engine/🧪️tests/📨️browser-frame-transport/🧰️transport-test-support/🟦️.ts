/** 🧰️ Browser frame transport test support: the resolved boot descriptor, the host appearance, platform and storage defaults, the fake Worker port and the transport factory the transport test modules share. */
import { fixtureOriginalWorkStock } from "@semio-tech/framework-actor/retained-turn/bootstrap/testing/fixtures";
import { BrowserFrameTransport } from "@semio-tech/framework-renderer-wgpu/browser-frame-transport";
import { type BrowserFrameUiMessage, type BrowserFrameWorkerMessage, type BrowserFrameWorkerPort } from "@semio-tech/framework-renderer-wgpu/browser-frame-transport/contract";
import { resolveWgpuBootDescriptor, type WgpuBootDescriptor, type WgpuHostAppearance, type WgpuHostStorageSnapshot } from "@semio-tech/framework-renderer-wgpu/boot-descriptor";


/** 🧭️ One resolved boot descriptor for a fixture transport — the shared resolver, never a hand
 * rolled literal, so these fixtures cannot drift from the shape the three real doors produce
 * (`🎯️targets/🧊️wgpu/🧭️boot-descriptor/🟦️.ts`). */
export function testBootDescriptor(variant: string): WgpuBootDescriptor {
  return resolveWgpuBootDescriptor({ defaultVariant: variant });
}

/** 🌓️ The appearance a realm that read nothing publishes — React's own no-window default. */
export const TEST_HOST_APPEARANCE: WgpuHostAppearance = { preference: "", systemDark: false };
export const TEST_HOST_PLATFORM = "MacIntel";
/** 🗄️ The storage snapshot a realm that persisted nothing publishes. */
export const TEST_HOST_STORAGE: WgpuHostStorageSnapshot = {};

type WorkerFrame = Extract<BrowserFrameWorkerMessage, { kind: "frame" }>;

export class FakeWorker implements BrowserFrameWorkerPort {
  onmessage: ((event: MessageEvent<BrowserFrameWorkerMessage>) => void) | null = null;
  onmessageerror: ((event: MessageEvent) => void) | null = null;
  onerror: ((event: ErrorEvent) => void) | null = null;
  readonly messages: BrowserFrameUiMessage[] = [];
  readonly transfers: Transferable[][] = [];
  terminated = false;

  postMessage(message: BrowserFrameUiMessage, transfer: Transferable[] = []): void {
    this.messages.push(message);
    this.transfers.push(transfer);
  }

  terminate(): void {
    this.terminated = true;
  }

  reply(message: BrowserFrameWorkerMessage): void {
    this.onmessage?.({ data: message } as MessageEvent<BrowserFrameWorkerMessage>);
  }

  replyFrame(frameSequence: number, generation: number, changes: Partial<Omit<WorkerFrame, "kind" | "frameSequence" | "generation">> = {}): void {
    this.reply({
      kind: "frame", lifecycle: 1, frameSequence, generation, mediaSlots: [], cursor: "default",
      fullscreen: null, requestFrame: false, nextDeadlineDelayMs: null, progress: 1, unsaved: false,
      workerDurationMs: 1, workerExecutingMs: 1, workerStepVerdict: "admitted", ...changes,
    });
  }
}

export function transport(worker: FakeWorker, hooks: { diagnostics?: string[]; directives?: number[]; faults?: string[]; turns?: string[]; now?: () => number; locale?: string } = {}): BrowserFrameTransport {
  return new BrowserFrameTransport({ originalWorkStock: fixtureOriginalWorkStock(),
    worker,
    boot: { extensionStoreConfigured: false,
      bindingsModuleUrl: "renderer.js",
      bindingsWasmUrl: "renderer_bg.wasm",
      canvas: {} as OffscreenCanvas,
      width: 800,
      height: 600,
      dpr: 2,
      locale: ("locale" in hooks ? hooks.locale : "en") as "en" | "de",
      descriptor: testBootDescriptor("s"),
      appearance: TEST_HOST_APPEARANCE,
      platform: TEST_HOST_PLATFORM,
      storage: TEST_HOST_STORAGE,
      catalog: { version: 1 as const, targets: [], hosts: [], playgrounds: [] },
    },
    setTimer: () => 1,
    clearTimer: () => {},
    now: hooks.now,
    onDirectives: (value) => hooks.directives?.push(value.generation),
    onDiagnostic: (value) => hooks.diagnostics?.push(`${value.channel}:${value.generation}:${value.frameSequence}:${value.json}`),
    onUiTurn: (outcome) => hooks.turns?.push(`${outcome.verdict}:${outcome.site}`),
    onFault: (code) => hooks.faults?.push(code),
  });
}
