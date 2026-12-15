/** 📁️ The per-user directory of the memos: `SEMIO_NX_ENGINE_REFERENCES_DIRECTORY` when it names an absolute path, else the platform cache directory of the user, so every process of the machine shares it.
 * @see ./🧬️schema/🔣️.json the limits */
export function nxEngineReferencesDirectoryV1(environment?: NodeJS.ProcessEnv, platform?: NodeJS.Platform, home?: string): string;
/** 🧊️ Opens the memo of one checkout: `references(path,scan)` answers a source's literal references from the sha256 of its current text (always read, never trusted from a file stamp, so a same-stamp rewrite cannot return stale references), else by one scan; `save()` writes only what the closure used, atomically, and never fails the caller (an absent, oversized, malformed or unwritable memo is an empty one). The text is read on every call, so a moved, replaced or in-place rewritten file is never answered from a stale entry.
 * @see ./🧬️schema/🔣️.json the memo format */
export function openNxEngineReferencesMemoV1(root: any, directory?: string): {
    references(path: any, scan: any): any;
    save(): boolean;
};
