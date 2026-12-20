/** 🛟️ The intact stored generations of the door, newest first: the current pointer, then each previous digest whose receipt names a loader; a generation counts only when its snapshot and loader hash to their names.
 * @see ./🔣️.json the policy, ../🟦️.ts the trampoline that runs the same store normally */
export function storedGenerationsV1(root: any, options?: {}): any[];
/** 🪂️ A module directory that lets the stored door resolve the third-party packages it leaves external while the dependency store of the checkout dangles: each package of the policy is copied (a plain tree below a `node_modules` folder, so the installed-version check of the stored door reads its own `package.json` and not the cache path) from the newest `<version>@@@1` entry of the download cache of the tools image, which is a different image from the dependency image and survives its retirement. The caller releases the owned directory after use. Answers `undefined` when no package is found.
 * @see ./🔣️.json the policy, ./🧪️tests/🟦️.ts */
export function rescueModulePathV1(root: any, options?: {}): { directory: string; release: () => void } | undefined;
/** 🛟️ Runs the command on the newest intact stored generation of the door after the live sealed modules failed to import, says so in English and German, and answers its exit status; with none intact it explains and answers 75 so a caller retries.
 * @see ./🧪️tests/🟦️.ts
 * @param {{root:any;argv:any;environment:any;error:any;spawnDoor?:any;say?:any;doorEntry?:string;cacheDirectory?:string;generations?:any;rescue?:(root:any)=>string|undefined}} options
 */
export function runStoredGenerationV1({ root, argv, environment, error, spawnDoor, say, doorEntry, cacheDirectory, generations, rescue }: {
    root: any;
    argv: any;
    environment: any;
    error: any;
    spawnDoor?: any;
    say?: any;
    doorEntry?: string;
    cacheDirectory?: string;
    generations?: any;
    rescue?: (root: any) => string | undefined;
}): Promise<any>;
/** 🚀️ Spawns one stored door generation the way the trampoline does: loader file, digest and role first, the snapshot on the fourth descriptor and a start report pipe on the fifth; signals are forwarded. */
export function spawnStoredDoorV1({ root, argv, environment, generation }: {
    root: any;
    argv: any;
    environment: any;
    generation: any;
}): Promise<any>;
