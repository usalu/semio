/** 📍️ The value at an RFC 6901 JSON pointer, `undefined` when a step is absent. */
export function jsonPointerValueV1(document: any, pointer: any): any;
/** 🔌️ Registers one more extraction format (a TOML key path, a validated designation): `extract(text, pointer, path, readOther)` returns the JSON value the observer depends on, or `undefined` when it is absent; every other file it reads goes through `readOther` and is named in the `paths` of the row. */
export function registerFieldExtractorV1(format: any, extract: any, { text }?: {
    text?: boolean;
}): void;
/** 🪪️ The identity of the code that extracts the fields of `format` (the source of its extractor), or undefined while none is registered: a stamp taken over rows of that format holds only while the extractor is the one it was taken under. */
export function fieldExtractorIdentityV1(format: any): string;
/** 🧮️ The fact of one field: its format, pointer and the digest of the value extracted from `read()` (the file text, or `undefined` when the file is absent); `!absent-file`, `!unparsable` and `!missing` digests keep every failure distinct from every value.
 * @param {string} path @param {string} format @param {string} pointer @param {() => string | undefined} read @param {(path: string) => string} [readOther] @param {readonly string[]} [paths] */
export function fieldFactV1(path: string, format: string, pointer: string, read: () => string | undefined, readOther?: (path: string) => string, paths?: readonly string[]): {
    format: any;
    pointer: any;
    digest: any;
    paths: any;
} | {
    format: any;
    pointer: any;
    digest: any;
    paths?: undefined;
};
/** 🔬️ Extracts once so a field value and its recorded digest refer to the same read. */
export function sampleFieldV1(path: any, format: any, pointer: any, read: any, readOther: any, paths: any): {
    fact: {
        format: any;
        pointer: any;
        digest: any;
        paths: any;
    } | {
        format: any;
        pointer: any;
        digest: any;
        paths?: undefined;
    };
    error: any;
    value?: undefined;
} | {
    fact: {
        format: any;
        pointer: any;
        digest: any;
        paths: any;
    } | {
        format: any;
        pointer: any;
        digest: any;
        paths?: undefined;
    };
    value: any;
    error?: undefined;
};
export function fieldDigestV1(value: any): string;
export function installedPackageFileV1(path: any): boolean;
