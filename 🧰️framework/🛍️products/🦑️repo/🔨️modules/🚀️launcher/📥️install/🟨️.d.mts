/** 🧱️ Argument vector that compiles the fixed seed source into the output executable. */
export function bootstrapSeedArgumentsV1(seed: string, output: string): string[];
/** 🔐️ Digest of the registry slice a seed is built for. */
export function registryAuthorityDigestV1(registry: { contract: unknown; selected: unknown; runtimes: unknown; implementation: { entries: unknown } }): string;
/** 💾️ The `open` flags a file is opened with to flush it on the platform. */
export function publicationAccessV1(platform: string): number;
/** 📍️ Whether atomic rename may publish a seed over this installation entry. */
export function replaceableBootstrapExecutableV1(file: string): boolean;
/** 🧷️ Whether an already identical physical seed sits at the path. */
export function sameBootstrapExecutableV1(file: string, digest: string, check: () => void): boolean;
/** 🦀️ The provisioned rustup executable for the exact dated toolchain lookup. */
export function bootstrapRustupV1(cargoHome: string, searchPath: string): string;
/** 🚪️ Publishes the managed `bun` entry next to the command and reports in both languages what happened; a foreign `bun` there stays. */
export function publishRuntimeEntryV1(destination: string, report?: (english: string, german: string) => void): { published: string[]; current: string[]; refused: string[] };
/** 🛫️ The outcome name of an exit status of `repo prelaunch`. */
export function prelaunchOutcomeV1(status: number | null): "clean" | "broken" | "cancelled" | "unavailable";
/** 🛫️ Runs an already installed `repo prelaunch` before the closure is built and reports in both languages; an absent or older command is unavailable, never a silent pass. */
export function prelaunchV1(executable: string, signal?: AbortSignal, host?: { exists(file: string): boolean; status(binary: string, args: string[], signal?: AbortSignal): Promise<number | null> }, report?: (english: string, german: string) => void): Promise<"clean" | "broken" | "cancelled" | "unavailable">;
