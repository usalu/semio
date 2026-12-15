/** 🪪️ The identity of one observation row: its canonical text, or `#` and the SHA-256 of that text when the text is longer than `ROW_KEY_TEXT_LIMIT_V1` (an analysis row carries kilobytes of nested facts, and a build keys every row of a graph: the key stays below 70 bytes however large the fact is); two rows have one key exactly when their canonical texts are equal, and a shared row object is keyed once. */
export function rowKeyV1(row: any): any;
/** 🟰️ Whether two facts are structurally the same, key order aside: true only where their canonical texts are equal, false wherever that cannot be told cheaply (NaN, objects with `toJSON`, members present on one side only), which the caller settles with {@link rowKeyV1}. An unchanged row of a patch is recognised without rendering a canonical text of it. */
export function sameFactV1(a: any, b: any): boolean;
/** 🗃️ Builds the inverted fact index: rows are interned once, and owners partition the pairs into classes of rows that share exactly the same consumers, so one stale row names its consumers without reading any fragment. */
export function createFactIndexV1(ownerRows: any): {
    version: number;
    owners: any[];
    rows: any[];
    classes: any[];
};
/** 🩹️ The in-memory model of the patch of a decoded fact index (a build patches the packed bytes instead, `../🌊️stream-patch`, and its tests compare the two). Replaces the consumers in `upserts` (their old classes disappear), adds rows to the consumers in `append`, drops `drop`, prunes unreferenced rows and rebuilds the partition once classes outgrow the owners or the class lists hold more than `compactionDuplication` times the rows (the duplication of an index patched generation after generation, which no comparison with the previous generation can see). */
export function patchFactIndexV1(index: any, { drop, upserts, append }: {
    drop?: any[];
    upserts?: Map<any, any>;
    append?: Map<any, any>;
}, { bulkRows }?: {
    bulkRows?: number;
}): {
    version: number;
    owners: any;
    rows: any;
    classes: any[];
};
/** ⚖️ Merges the classes of an index into the coarsest exact partition: rows with the same consumers share one class. */
export function refineFactIndexV1(index: any): {
    version: number;
    owners: any;
    rows: any;
    classes: any[];
};
/** 📚️ The sorted consumers of every row, as `[rowKey, names]` pairs. */
export function factConsumersV1(index: any): any;
/** 🕵️ Finds exactly the stale rows among `ids`: a holding chunk is cleared by one call, a failing one is bisected within a call budget, then checked row by row. */
export function staleFactRowsV1(index: any, ids: any, hold: any, { signal, progress, chunk, parallel, budget }?: {
    chunk?: number;
    parallel?: number;
    budget?: number;
}): Promise<{
    stale: Set<any>;
    calls: number;
}>;
/** 🧭️ Selects the classes naming one of `only` and the distinct rows they list. */
export function selectFactClassesV1(index: any, only: any): {
    classes: any[];
    ids: any[];
};
/** 🧱️ Consumers of the stale rows in the classes. */
export function staleConsumersV1(index: any, classes: any, stale: any): Set<any>;
/** 🧭️ The names of up to `limit` owners, derived ones left out, that hold each of the `wanted` rows, in the order of `classes`: one pass over the classes and one set lookup per row of a class, never a pass over the classes per row (a stale set of tens of thousands of rows with no owner to name used to read every class tens of thousands of times). */
export function rowOwnerNamesV1(index: any, classes: any, wanted: any, isDerived: any, limit?: number): Map<any, any>;
export const ROW_KEY_TEXT_LIMIT_V1: number;
