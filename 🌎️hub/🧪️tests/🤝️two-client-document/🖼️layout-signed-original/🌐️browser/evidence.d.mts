/** 📦️ Publishes bounded, sanitized evidence from the owned signed Layout journey. */
export function publishSignedLayoutEvidenceV1(input: Readonly<{
  root: string;
  scratch: string;
  kind: "original" | "pointer";
  sourceDigest: string;
  activationSha256: string;
  spaceId: string;
  documentId: string;
}>): Readonly<{
  version: 1;
  kind: "original" | "pointer";
  sourceDigest: string;
  activationSha256: string;
  scopeSha256: string;
  complete: boolean;
  steps: readonly Readonly<{ name: string; detail: Readonly<Record<string, unknown>> }>[];
  canvasSha256?: string;
  canvasSamples?: Readonly<{ version: 1; baseline: string; issuing: string; otherBefore: string; otherAfter: string }>;
}>;
