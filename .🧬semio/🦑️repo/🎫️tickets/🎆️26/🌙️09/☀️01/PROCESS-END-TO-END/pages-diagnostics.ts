type Diagnostic =
  | { kind: "response"; url: string; status: number; injected: boolean }
  | { kind: "failure"; url: string; reason: string; expectedCancellation: boolean };

/** 🩺 Classifies browser network diagnostics against explicit test intent. */
export function acceptsDiagnostic(event: Diagnostic, origin: string, failurePart?: string): boolean {
  const url = new URL(event.url);
  if (url.origin !== origin) return true;
  if (event.kind === "failure") return event.expectedCancellation && event.reason === "net::ERR_ABORTED";
  return event.status < 400 || (event.status === 503 && event.injected && url.pathname === failurePart);
}
