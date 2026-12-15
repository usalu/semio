/** 🎫️ The inventory names a process found present under a storage consumer, each with the path and stamp of its leaf and the no-follow ancestry the session admitted, bounded to `maximum` names (the oldest leaves first): `remember(name, path, stamp, ancestry)` after a session saw the leaf, `holds(name, recheck)` answers whether the admitted ancestry still holds (`recheck(ancestry)` throws when a directory above was replaced, moved or became a link) and one `lstat` finds the same single-link file; a name whose leaf or ancestry changed or vanished is forgotten and must be asked in a session again (which then decides: a vanished leaf is a miss, a change during that look a refusal), `stats()` counts names held, hits, misses and names newly remembered (a name seen again while held is not counted twice). Every inventory record is content addressed (its name is its digest), so a leaf with an unchanged stamp is the record the session verified; a later ask needs no consumer of the mounted image.
 * @see ../🧬️schema/🔣️.json `verifiedNamesMaximum` */
export function createVerifiedPresenceV1({ maximum, stat }: {
    maximum: any;
    stat?: (path: any) => import("fs").BigIntStats;
}): Readonly<{
    remember(name: any, path: any, stamp: any, ancestry?: any): void;
    /** @param {string} name @param {(ancestry: unknown) => void} [recheck] */
    holds(name: string, recheck?: (ancestry: unknown) => void): boolean;
    has: (name: any) => boolean;
    stats: () => Readonly<{
        hits: number;
        misses: number;
        remembered: number;
        names: number;
    }>;
}>;
export function inventoryLeafStampV1(row: any): string;
