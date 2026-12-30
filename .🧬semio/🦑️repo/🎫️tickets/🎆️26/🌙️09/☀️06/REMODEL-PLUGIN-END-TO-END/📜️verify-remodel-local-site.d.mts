export function readRemodelBrowserEvidenceV1(directory: string, receiptSha256: string, expectedCoreSha256: string, signal?: AbortSignal): Promise<Readonly<{ runtimeManifestSha256: string }>>;
