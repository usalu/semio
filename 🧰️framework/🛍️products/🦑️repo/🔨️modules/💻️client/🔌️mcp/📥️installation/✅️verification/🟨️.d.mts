export type NativeReleaseExecutableV1 = Readonly<{ name: string; sha256: string; bytes: number }>;

export type NativeReleaseReceiptV1 = Readonly<{
    version: 1;
    source: string;
    lock: string;
    configuration: string;
    toolchain: string;
    toolchainIdentity: string;
    recipe: string;
    plan: string;
    observation: string;
    grantFormat?: number;
    binary: NativeReleaseExecutableV1;
    dispatcher?: NativeReleaseExecutableV1;
    adopted?: Readonly<{ generation: string; binary: string; release: string }>;
}>;

type NativeRepoSelectionOptionsV1 = Readonly<{
    platform?: string;
    home?: string;
    localAppData?: string;
    bootstrap?: string;
}>;

export function nativeRepoLayoutV1(platform: string, home: string, localAppData: string): { root: string; directory: string; executable: string };
export function nativeRepoExecutableEvidenceV1(file: string, check: () => void, platform?: string): { digest: string; bytes: number };
export function nativeRepoDigestV1(file: string, check: () => void, platform?: string): string;
export function launcherSeedV1(file: string, platform: string): boolean;
export function verifyNativeReleaseReceiptV1(text: string, platform: string, binaryDigest: string, bytes: number): NativeReleaseReceiptV1;
export function verifiedNativeRepoV1(options?: NativeRepoSelectionOptionsV1): string;
export function verifiedInstalledNativeReleaseV1(options?: NativeRepoSelectionOptionsV1): Readonly<{ executable: string; digest: string; releaseDigest: string }> | undefined;
export function registryHandoffRefusedV1(executable: string, root: string, environment?: Readonly<Record<string, string | undefined>>, probe?: string): boolean;
export function launcherHandoffRefusedV1(published: string, root: string, environment?: Readonly<Record<string, string | undefined>>): boolean;
