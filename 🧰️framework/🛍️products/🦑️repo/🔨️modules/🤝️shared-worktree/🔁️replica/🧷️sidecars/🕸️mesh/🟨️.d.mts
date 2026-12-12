/** 🕸️ Declares the mesh script for its TypeScript consumers (tests, healer and the sidecar host); the script itself stays a plain `.mjs` so it runs without a type step. */
export type MeshRowV1 = Readonly<Record<string, any>>;
/** 🖥️ The platform names of the mesh. */
export type MeshPlatformV1 = "macos" | "windows" | "linux";
/** 📐️ The mesh schema document. */
export const meshSchemaV1: MeshRowV1;
/** 📐️ The mesh policy (`Policy` of the schema). */
export const meshPolicyV1: MeshRowV1;
/** 🗣️ A typed mesh notice, both languages filled in. */
export function meshNoticeV1(key: string, params?: Readonly<Record<string, unknown>>): Readonly<{ key: string; params: Readonly<Record<string, string>>; en: string; de: string }>;
/** 🖥️ The mesh platform name of a Node platform. */
export const meshPlatformV1: (platform?: string) => MeshPlatformV1;
/** 🔑️ The fingerprint of a public key. */
export function meshFingerprintV1(publicKey: string): string;
/** 🚪️ The verdict on one gate command. */
export function meshGateVerdictV1(command: string, policy?: MeshRowV1): MeshRowV1 & { readonly ok: boolean };
/** 🔄️ Whether a key of this age rotates or stays. */
export const meshRotationV1: (createdMs: number, nowMs: number, policy?: MeshRowV1) => "rotate" | "keep";
/** 📇️ The roster entries that are not revoked and not expired. */
export function meshUsableRosterV1(roster: readonly MeshRowV1[], revocations: readonly MeshRowV1[], nowMs: number, policy?: MeshRowV1): MeshRowV1[];
/** 🔑️ The `authorized_keys` text of the usable roster. */
export function meshAuthorizedKeysV1(input: MeshRowV1): string;
/** 🔑️ The `known_hosts` text of the usable roster. */
export function meshKnownHostsV1(input: MeshRowV1): string;
/** 🔑️ The host key active at `nowMs`. */
export function meshActiveHostKeyV1(keys: readonly MeshRowV1[], nowMs: number): MeshRowV1 | undefined;
/** 📂️ The mesh directory of this account. */
export function meshDirectoryV1(environment?: Readonly<Record<string, string | undefined>>, platform?: MeshPlatformV1): string;
/** 📂️ The installed entry directory of the mesh. */
export function meshEntryDirectoryV1(environment?: Readonly<Record<string, string | undefined>>, platform?: MeshPlatformV1): string;
/** 🧰️ The first existing binary of a kind on a platform. */
export const meshBinaryV1: (kind: string, platform?: MeshPlatformV1) => string | undefined;
/** 🗂️ The store paths of the mesh. */
export function meshStorePathsV1(storeRoot: string): Readonly<Record<string, any>>;
/** 📇️ The roster, the revocations and the state rows of the store, validated by `validate`. */
export function meshReadStoreV1(storeRoot: string, validate?: (definition: string, value: unknown) => boolean): Readonly<{ roster: readonly MeshRowV1[]; revocations: MeshRowV1 }>;
/** 🚫️ Appends one revocation row. */
export function meshRevokeV1(storeRoot: string, row: MeshRowV1): MeshRowV1;
/** 🔑️ Ensures the keys of one kind exist and rotate in time. */
export function meshEnsureKeysV1(directory: string, origin: string, kind: string, nowMs: number, revokedKeys: ReadonlySet<string> | readonly string[], platform?: MeshPlatformV1, policy?: MeshRowV1): Readonly<{ keys: readonly MeshRowV1[]; notices: readonly MeshRowV1[] }>;
/** 🚪️ The gate command line of this platform. */
export function meshGateCommandV1(directory: string, platform?: MeshPlatformV1): string;
/** 📜️ The launch scripts by file name. */
export function meshLaunchScriptsV1(): Readonly<Record<string, string>>;
/** ⚙️ The `sshd_config` text. */
export function meshSshdConfigV1(input: MeshRowV1): string;
/** 🛎️ The service definition file and text of this platform. */
export function meshServiceDefinitionV1(directory: string, platform?: MeshPlatformV1, home?: string): Readonly<{ file: string; text: string }>;
/** 🛎️ The state of the mesh service. */
export function meshServiceStateV1(platform?: MeshPlatformV1): string;
/** 🛎️ Installs the service definition; answers the notice when it changed something. */
export function meshInstallServiceV1(directory: string, platform?: MeshPlatformV1): MeshRowV1 | undefined;
/** 🧱️ Provisions the mesh of this machine. */
export function meshProvisionV1(input: MeshRowV1): MeshRowV1 & Readonly<{ roster: readonly MeshRowV1[] }>;
/** 📞️ Calls a peer over ssh. */
export function meshCallV1(input: MeshRowV1): Promise<MeshRowV1>;
/** 🔎️ The stopped processes and zombies of this machine. */
export function meshProcessCensusV1(directory: string, nowMs?: number, platform?: MeshPlatformV1): MeshRowV1;
/** 🚪️ The status of the gate. */
export function meshGateStatusV1(directory: string, platform?: MeshPlatformV1, nowMs?: number): MeshRowV1;
/** ▶️ Resumes the stopped agent processes `pids`. */
export function meshResumeV1(directory: string, pids: readonly (string | number)[], platform?: MeshPlatformV1, policy?: MeshRowV1): Readonly<{ resumed: number[]; refused: number[] }>;
/** 🧹️ Reaps the parents of zombies. */
export function meshReapV1(directory: string, platform?: MeshPlatformV1, policy?: MeshRowV1): Promise<MeshRowV1>;
/** 🔁️ Restarts the replica daemon of this machine. */
export function meshRestartReplicaV1(platform?: MeshPlatformV1): MeshRowV1;
/** 📦️ The bytes of the adoption stream of this directory. */
export function meshAdoptStreamV1(directory: string): Generator<Uint8Array>;
/** 📥️ Adopts the code of `digest` from `stream`. */
export function meshAdoptV1(digest: string, stream: AsyncIterable<Uint8Array> | Iterable<Uint8Array>, platform?: MeshPlatformV1): Promise<MeshRowV1>;
/** 🗑️ Collects the disk of this machine. */
export function meshCollectV1(directory: string, platform?: MeshPlatformV1): MeshRowV1;
/** 🚪️ Runs one gated command for a peer. */
export function meshGateV1(peer: string, command: string | undefined, directory?: string, platform?: MeshPlatformV1): Promise<number>;
/** 📋️ The report of the serve loop. */
export function meshServeReportV1(directory: string, nowMs?: number): MeshRowV1;
/** 🕸️ The serve loop of the mesh: runs until it is stopped; resolves to its exit code. */
export function meshServeV1(directory?: string, platform?: MeshPlatformV1): Promise<number>;
