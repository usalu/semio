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
