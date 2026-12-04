/** 🧭 Observe preview recovery before capturing retry evidence. */
type ReceiptFailure = { phase: string; name: string } | undefined;
type Ports = {
  now: () => number;
  probe: (timeout: number) => Promise<boolean>;
  sleep: (milliseconds: number) => Promise<unknown>;
  capture: () => unknown | Promise<unknown>;
};

export function previewWaitMillisecondsV1(value: string | undefined): number | undefined {
  if (value === undefined) return 300000;
  if (!/^[0-9]+$/u.test(value)) return undefined;
  const seconds = Number(value);
  return Number.isSafeInteger(seconds) && seconds >= 1 && seconds <= 3600 ? seconds * 1000 : undefined;
}

export function isRecordedReceiptTimeoutV1(error: unknown, failure: ReceiptFailure, phase: string): boolean {
  return error instanceof DOMException && error.name === "TimeoutError" && failure?.phase === phase && failure.name === "TimeoutError";
}

export async function capturePreviewAfterV1(enabled: boolean, timedOut: boolean, waitMilliseconds: number, ports: Ports): Promise<void> {
  if (!enabled) return;
  if (timedOut) {
    const deadline = ports.now() + waitMilliseconds;
    while (ports.now() < deadline) {
      try {
        if (await ports.probe(Math.min(2000, deadline - ports.now()))) break;
      } catch {}
      const remaining = deadline - ports.now();
      if (remaining > 0) await ports.sleep(Math.min(500, remaining));
    }
  }
  try { await ports.capture(); } catch {}
}
