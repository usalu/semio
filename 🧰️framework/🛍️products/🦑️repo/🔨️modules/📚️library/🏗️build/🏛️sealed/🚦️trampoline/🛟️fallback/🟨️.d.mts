/** 🛟️ The intact stored generations of the door, newest first: the current pointer, then each previous digest whose receipt names a loader; a generation counts only when its snapshot and loader hash to their names.
 * @see ./🔣️.json the policy, ../🟦️.ts the trampoline that runs the same store normally */
export function storedGenerationsV1(root: any, options?: {}): any[];
/** 🛟️ Runs the command on the newest intact stored generation of the door after the live sealed modules failed to import, says so in English and German, and answers its exit status; with none intact it explains and answers 75 so a caller retries.
 * @see ./🧪️tests/🟦️.ts
 * @param {{root:any;argv:any;environment:any;error:any;spawnDoor?:any;say?:any;doorEntry?:string;cacheDirectory?:string;generations?:any}} options
 */
export function runStoredGenerationV1({ root, argv, environment, error, spawnDoor, say, doorEntry, cacheDirectory, generations }: {
    root: any;
    argv: any;
    environment: any;
    error: any;
    spawnDoor?: any;
    say?: any;
    doorEntry?: string;
    cacheDirectory?: string;
    generations?: any;
}): Promise<any>;
/** 🚀️ Spawns one stored door generation the way the trampoline does: loader file, digest and role first, the snapshot on the fourth descriptor and a start report pipe on the fifth; signals are forwarded. */
export function spawnStoredDoorV1({ root, argv, environment, generation }: {
    root: any;
    argv: any;
    environment: any;
    generation: any;
}): Promise<any>;
