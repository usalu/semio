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
/** 🔎️ The verdict on a hardware address as a wake-on-LAN target. */
export function meshMacVerdictV1(mac: string, policy?: MeshRowV1): "usable" | "malformed" | "zero" | "placeholder" | "multicast" | "locally-administered";
/** 🛣️ The device of the default route from the platform's route output. */
export function meshRouteDeviceV1(platform: MeshPlatformV1, text: string): string | null;
/** 🏷️ The hardware address of a device from the platform's address listing. */
export function meshHardwareAddressV1(platform: MeshPlatformV1, text: string, device: string): string | null;
/** 🧲️ The hardware address of the interface that carries the default route of this machine. */
export function meshDefaultRouteMacV1(platform?: MeshPlatformV1, execute?: (command: string, args: string[]) => Readonly<{ status: number | null; stdout: string }>): string | null;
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
export function meshGateStatusV1(directory: string, platform?: MeshPlatformV1, nowMs?: number, partsMilliseconds?: number): Readonly<{ version: 1; platform: MeshPlatformV1; wallMs: number; boot: MeshRowV1 | null; disk: MeshRowV1 | null; blocked: MeshRowV1 | null; mounts: readonly MeshRowV1[] | null; [key: string]: any }>;
/** ▶️ Resumes the stopped agent processes `pids`. */
export function meshResumeV1(directory: string, pids: readonly (string | number)[], platform?: MeshPlatformV1, policy?: MeshRowV1): Readonly<{ resumed: number[]; refused: number[] }>;
/** 🧹️ Reaps the parents of zombies. */
export function meshReapV1(directory: string, platform?: MeshPlatformV1, policy?: MeshRowV1): Promise<MeshRowV1>;
/** 🔢️ The version of the gate script. */
export const meshGateVersionV1: number;
/** 🔢️ The gate version a script text declares, `0` when it declares none. */
export const meshGateVersionOfV1: (text: unknown) => number;
/** 🥾️ What the boot program of this machine knows about itself. */
export function meshBootStatusV1(platform?: MeshPlatformV1, nowMs?: number): Readonly<{ stall: MeshRowV1 | null; engine: string; [key: string]: any }>;
/** 🧱️ The `boot` and `disk` blocks of `status`, computed in a killable child. */
export function meshStatusPartsV1(directory: string, platform: MeshPlatformV1, nowMs: number, partsMilliseconds?: number): Readonly<{ boot: MeshRowV1 | null; disk: MeshRowV1 | null; blocked: MeshRowV1 | null }>;
/** 🗂️ The mount table below the home folder, the worktree and `/Volumes`, `null` when it did not answer. */
export function meshMountsV1(platform?: MeshPlatformV1, worktree?: string): readonly MeshRowV1[] | null;
/** 🔎️ What `lstat` of `path` answers, asked in a killable child. */
export function meshPathKindV1(path: string): "file" | "directory" | "symlink" | "fifo" | "socket" | "device" | "missing" | "error" | "no-answer";
/** 🏷️ The BSD file flags of `path`, `null` off macOS or without an answer. */
export function meshPathFlagsV1(path: string, platform?: MeshPlatformV1): string | null;
/** 🚪️ Whether the first byte of `path` can be read, asked in a killable child. */
export function meshPathOpenV1(path: string): "opens" | "denied" | "missing" | "error" | "blocked";
/** 📊️ The sizes of the disk categories, largest first. */
export function meshDiskCensusV1(platform?: MeshPlatformV1, environment?: Readonly<Record<string, string | undefined>>, budgetMs?: number): MeshRowV1[];
/** 🧮️ The disk block of `status`. */
export function meshDiskStatusV1(directory: string, platform?: MeshPlatformV1, nowMs?: number, environment?: Readonly<Record<string, string | undefined>>): Readonly<{ categories: MeshRowV1[]; [key: string]: any }>;
/** 🧯️ The text of a failed command. */
export const meshCommandFailureV1: (out: Readonly<{ stderr?: string | null; status?: number | null; signal?: string | null; error?: Readonly<{ code?: string; message?: string }> }>, command: string) => string;
/** 🆔️ Whether the replica service runs under another pid than `before` within the confirm window. */
export function meshReplicaChangedV1(before: number | null, platform: MeshPlatformV1, policy?: MeshRowV1, pidOf?: (platform: MeshPlatformV1) => number | null, sleep?: (milliseconds: number) => void): boolean;
/** 🧩️ Installs the native binary a sealed snapshot carries, `null` when it carries none. */
export function meshAdoptNativeV1(entry: string, directory: string, digest: string, platform?: MeshPlatformV1): Promise<MeshRowV1 | null>;
/** 🔁️ Restarts the replica daemon of this machine. */
export function meshRestartReplicaV1(platform?: MeshPlatformV1): MeshRowV1;
/** 📦️ The bytes of the adoption stream of this directory. */
export function meshAdoptStreamV1(directory: string): Generator<Uint8Array>;
/** 📥️ Adopts the code of `digest` from `stream`. */
export function meshAdoptV1(digest: string, stream: AsyncIterable<Uint8Array> | Iterable<Uint8Array>, platform?: MeshPlatformV1, restart?: (platform: MeshPlatformV1) => unknown): Promise<MeshRowV1>;
/** 🖼️ One build image of a retirement round and what became of it. */
export type MeshImageRowV1 = Readonly<{ name: string; bytes: number; freedBytes: number; state: string; notice: MeshRowV1 }>;
/** 🗑️ What a collect round did. */
export type MeshCollectResultV1 = Readonly<{ floorBytes: number; freeBeforeBytes: number | null; freeAfterBytes: number | null; freedBytes: number; reached: boolean; steps: MeshRowV1[]; remaining: MeshRowV1[]; blocked: MeshRowV1[]; images: MeshImageRowV1[] }>;
/** 🖼️ The seams of the build image retirement of collect: free bytes, mounted, open holders, plain detach, cancellation and the spent time budget; each defaults to the system. */
export interface MeshImagePortsV1 {
  free?(): number | null;
  mounted?(mount: string): boolean;
  open?(mount: string): readonly number[];
  detach?(mount: string): boolean;
  cancelled?(): boolean;
  spent?(): boolean;
  nested?(mount: string): readonly string[];
}
/** 🖼️ Retires build images below the hard floor, least recently written first, never a held or recently written one. */
export function meshRetireImagesV1(directory: string, category: Readonly<{ roots: readonly string[] }>, floorBytes: number, nowMs: number, deadline: number, ports: MeshImagePortsV1): MeshImageRowV1[];
/** 🗑️ Collects the disk of this machine. */
export function meshCollectV1(directory: string, platform?: MeshPlatformV1, environment?: Record<string, string | undefined>, floorBytes?: number, nowMs?: number, imagePorts?: MeshImagePortsV1): MeshCollectResultV1;
/** 🚪️ Runs one gated command for a peer. */
export function meshGateV1(peer: string, command: string | undefined, directory?: string, platform?: MeshPlatformV1): Promise<Readonly<{ status: number; answer: MeshRowV1 }>>;
/** 📋️ The report of the serve loop. */
export function meshServeReportV1(directory: string, nowMs?: number): MeshRowV1;
/** 🕸️ The serve loop of the mesh: runs until it is stopped; resolves to its exit code. */
export function meshServeV1(directory?: string, platform?: MeshPlatformV1): Promise<number>;
/** 🪪️ The addresses a machine publishes: the IPv4 addresses of its real adapters, virtual adapters left out. */
export function meshPublishedAddressesV1(table: Readonly<Record<string, readonly MeshRowV1[] | undefined>>, policy?: MeshRowV1): string[];
/** 🔬️ What a login probe says: ok when the gate answered, else the reason. */
export function meshProbeReasonV1(outcome: Readonly<{ status: number; answer?: unknown; error?: string }>): Readonly<{ ok: boolean; reason: string }>;
/** 🗓️ The peers whose login probe is due, at most a batch. */
export function meshProbeDueV1(input: MeshRowV1): string[];
/** 📡️ One probe round: the probes of the roster peers after pinging the due ones. */
export function meshProbeRoundV1(input: MeshRowV1): Promise<Readonly<Record<string, MeshRowV1>>>;
