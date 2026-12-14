import type { BrowserContextOptions } from "playwright";
import type { parseHubSessionCapabilityV1 } from "@semio-tech/framework/directory/sign-in";

export function runSignedLayoutOriginalJourneyV1(options: Readonly<{
  appOrigin: string;
  session: NonNullable<ReturnType<typeof parseHubSessionCapabilityV1>>;
  spaceId: string;
  documentId: string;
  outDir: string;
  fixture: Readonly<{ base64: string; name: string; mime: string; width: number; height: number; address: string }>;
  storageState?: BrowserContextOptions["storageState"];
  signal?: AbortSignal;
}>): Promise<Readonly<{ complete: boolean; steps: readonly Readonly<{ name: string; detail: unknown }>[] }>>;
