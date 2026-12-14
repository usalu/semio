import type { BrowserContextOptions } from "playwright";
import type { parseHubSessionCapabilityV1 } from "@semio-tech/framework/directory/sign-in";

export function runSignedLayoutPointerJourneyV1(options: Readonly<{
  appOrigin: string;
  session: NonNullable<ReturnType<typeof parseHubSessionCapabilityV1>>;
  spaceId: string;
  documentId: string;
  disposableDocumentId: string;
  outDir: string;
  storageState?: BrowserContextOptions["storageState"];
  signal?: AbortSignal;
}>): Promise<Readonly<{ complete: boolean; steps: readonly unknown[] }>>;
