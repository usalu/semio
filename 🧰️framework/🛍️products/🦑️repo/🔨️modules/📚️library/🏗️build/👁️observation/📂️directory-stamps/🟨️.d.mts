/** 🏷️ The stamp of a directory as a stat reports it: modification time, change time, inode and size, with the later of the two times a caller needs to judge whether the stamp is calm. */
export function directoryStampV1(status: any): Readonly<{
    text: string;
    touchedMs: number;
}>;
/** 📂️ The memo of directory facts by the stamps of the directories that produced them: `record` keeps a fact with the stamp of every directory its computation listed, `lookup` returns it again while each of those directories still has that stamp (one stat each, supplied by `current`). A fact whose computation listed a directory that failed (`null` row) or whose stamp is younger than `calmMilliseconds` is not remembered, because a change inside the same clock tick would keep its stamp. Every dependency is a listing, so a name added, removed or renamed in any of those directories moves its stamp and drops the fact.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🟦️.ts */
export function createDirectoryFactMemoV1(options?: {}): {
    counts: () => {
        entries: number;
        hits: number;
        misses: number;
        recorded: number;
        refused: number;
    };
    entries: () => Map<any, any>;
    clear: () => void;
    lookup(directory: any, current: any): any;
    record(directory: any, consulted: any, fact: any, now?: number): boolean;
};
