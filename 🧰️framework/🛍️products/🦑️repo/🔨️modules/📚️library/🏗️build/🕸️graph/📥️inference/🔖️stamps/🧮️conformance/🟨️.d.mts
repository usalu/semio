/** 🧮️ Renders a text of the catalogue in one language. */
export function conformanceTextV1(key: any, language: any, fields?: {}): any;
/** 🔬️ The sorted module specifiers one source file imports directly (static, dynamic, re-export and require). */
export function directImportsV1(text: any): any[];
/** 🕸️ Requests only the ordered observations needed to discover the conformance closure.
 * @returns {Generator<{kind:"file"|"text",path:string},string[],string|boolean>} */
export function conformanceSourceProbesV1(entries: any, root: any): Generator<{
    kind: "file" | "text";
    path: string;
}, string[], string | boolean>;
/** 📂️ Observes conformance imports below the entries with the retained producer's synchronous Source port. */
export function closureFilesV1(entries: any, root: any, read?: (path: any) => string, fileExists?: (path: any) => boolean): string[];
/** 🏷️ The key a stored record lives under: the content digest of the closure, the schemas, the fixtures, the corpus manifest and the corpus code. */
export function closureKeyV1(id: any, files: any, shaOf: any): string;
/** 🧬️ The digest of the declared schemas of a provider: canonical content, so a formatting edit counts for nothing and a structural one counts. */
export function schemaDigestV1(schemas: any, root: any, read?: (path: any) => string): string;
/** 📥️ The digest of the direct import lists of the entry files of a provider, so an added, removed or redirected import always counts. */
export function importsDigestV1(entries: any, root: any, read?: (path: any) => string): string;
/** 🧪️ Evaluates the corpus of one provider with its runner: one digest per case, the schema and import digests, and what the cases covered. */
export function evaluateProviderV1({ id, root, runners, provider, read }: {
    id: any;
    root: any;
    runners: any;
    provider?: any;
    read?: (path: any) => string;
}): Promise<{
    cases: {
        [k: string]: string;
    };
    covered: any;
    schema: string;
    imports: string;
}>;
/** 🛡️ True when a stored record is well formed, belongs to the key and its stamp is the one its parts make: a record that does not check is never trusted. */
export function recordHoldsV1(record: any, { id, key, declared }: {
    id: any;
    key: any;
    declared: any;
}): boolean;
/** 💾️ Reads the local record of a key, or undefined when it is absent, damaged or does not hold. */
export function readRecordV1(directory: any, id: any, key: any, declared: any, read?: (path: any) => string): any;
/** 📝️ Writes the record of a key atomically; a failing write only costs the next process its evaluation. */
export function writeRecordV1(directory: any, record: any): boolean;
/** 🧾️ Computes the exact key of the producer's conformance inputs with an owned Source reader. */
export function observeConformanceKeyV1(id: any, root: any, provider: any, codeFiles: any, read: any, shaOf: any, fileExists: any): string;
/** 🔏️ Returns only a valid local receipt for the exact held key; missing proof cannot imply an unavailable stamp. */
export function readBoundedConformanceStampV1(directory: any, id: any, key: any, declared: any, maximumBytes: any): any;
/** 🛰️ Resolves the stamp of a derived inferrer: the local record of its closure key, else the fleet's (re-checked here), else one evaluation of the corpus within `timeoutMilliseconds`; unavailable (never an error) when none of them works, which makes the files of the inferrer count as content again.
 * @param {{ id: string, declared: string, root: string, directory: string, runners: any, fleet?: any, provider?: any, timeoutMilliseconds?: number, signal?: AbortSignal, now?: () => number, read?: (path: string) => string, shaOf?: (path: string) => string, codeFiles?: readonly string[] }} options */
export function resolveStampV1({ id, declared, root, directory, runners, fleet, provider, timeoutMilliseconds, signal, now, read, shaOf, codeFiles }: {
    id: string;
    declared: string;
    root: string;
    directory: string;
    runners: any;
    fleet?: any;
    provider?: any;
    timeoutMilliseconds?: number;
    signal?: AbortSignal;
    now?: () => number;
    read?: (path: string) => string;
    shaOf?: (path: string) => string;
    codeFiles?: readonly string[];
}): Promise<{
    status: string;
    id: string;
    key: string;
    stamp: any;
    record: any;
    readonly reason?: undefined;
} | {
    status: string;
    id: string;
    reason: string;
    key?: undefined;
    stamp?: undefined;
    record?: undefined;
}>;
/** 📐️ The declared kinds a corpus left unexercised, as `category:name`: the coverage law, so a provider that gains a kind without a fixture fails a test instead of passing unnoticed. */
export function coverageViolationsV1(declared: any, covered: any): any[];
/** 🔍️ The periodic full audit: infers the sampled projects completely again and compares the result with the stored record, so a behaviour change on an input shape the corpus lacks is found by the fleet's capable machine instead of by a developer. `infer(project)` and `stored(project)` answer JSON; progress and cancellation are honoured between projects.
 * @param {{ projects: readonly string[], infer: (project: string) => Promise<unknown>, stored: (project: string) => Promise<unknown>, signal?: AbortSignal, progress?: (row: { checked: number, total: number }) => void }} options */
export function runConformanceAuditV1({ projects, infer, stored, signal, progress }: {
    projects: readonly string[];
    infer: (project: string) => Promise<unknown>;
    stored: (project: string) => Promise<unknown>;
    signal?: AbortSignal;
    progress?: (row: {
        checked: number;
        total: number;
    }) => void;
}): Promise<{
    version: number;
    checked: number;
    same: number;
    differing: {
        project: string;
        fresh: string;
        stored: string;
    }[];
    failed: {
        project: string;
        message: string;
    }[];
}>;
/** 🗒️ The one line a finished audit reports in a language. */
export function auditReportTextV1(report: any, language: any): any;
/** 🗣️ The texts of the conformance stamps in every language: `{name}` placeholders, English first, German second. */
export const CONFORMANCE_TEXTS_V1: {
    languages: string[];
    texts: {
        "stamp.stored": {
            en: string;
            de: string;
        };
        "stamp.fleet": {
            en: string;
            de: string;
        };
        "stamp.computed": {
            en: string;
            de: string;
        };
        "stamp.unavailable": {
            en: string;
            de: string;
        };
        "audit.clean": {
            en: string;
            de: string;
        };
        "audit.differs": {
            en: string;
            de: string;
        };
    };
};
/** 📜️ The admitted corpus manifest: per derived inferrer its entries, schemas, fixtures and runner. */
export const CONFORMANCE_CORPUS_V1: Readonly<{
    $schema: string;
    version: number;
    providers: {
        "input-precision": {
            entries: string[];
            schemas: string[];
            fixtures: {
                main: string;
                dialects: string;
                router: string;
            };
            runner: string;
        };
        "package-managers": {
            entries: string[];
            schemas: string[];
            fixtures: {
                roles: string;
                policy: string;
            };
            runner: string;
        };
    };
}>;
/** 📏️ The declaration shared by the retained and bounded native closure readers. */
export const CONFORMANCE_SOURCE_POLICY_V1: {
    revision: number;
    expression: string;
    suffixes: string[];
    receiptInputs: string[];
    minimumLexicalWork: number;
    maximumWorkPerSourceByte: number;
};
export function canonicalJsonV1(value: any): string;
export function sha256V1(data: any): string;
export function stampOfV1(declared: any, parts: any): string;
/** 🧭️ The kinds a provider declares, read from its own schema or table: what its corpus has to cover. */
export const DECLARED_KINDS_V1: Readonly<{
    "input-precision": (root: any) => {
        read: any;
    };
    "package-managers": (root: any) => {
        manager: string[];
        ecosystem: string[];
    };
}>;
export function sampleNamesV1(names: any, count: any, seed: any): any[];
