/** 🧒️ One child of the pool: ONE process, ONE owner at a time (an owner is CPU bound JavaScript, so the cores of a machine are used by processes and not by slots of one event loop), which opens the wave under this machine's root once, walks the list from its own start (see {@link pullOwnerPoolV1}), claims, infers and publishes, and is replaced by the supervisor when its resident memory passed `recycleMegabytes` after an owner or its age passed the lifetime (the allocator never returns memory, so a fresh process is the only way to give it back). It reports one JSON object per line (`ready`, `beat`, `done`, `end`: resident size, the cpu and wall time of every owner, the claim statistics); a line `drain` on its input, or the end of its input (the supervisor died), makes it stop after the owner in flight, and a watchdog thread (see the watchdog member) ends the process within seconds when its pool is gone or no longer works its wave, even while an owner holds its event loop. `driver` is the module that opens the inference (the real one unless a test brings another). */
export function runOwnerPoolChildV1({ args, write, input, environment }: {
    args: any;
    write: any;
    input: any;
    environment?: NodeJS.ProcessEnv;
}): Promise<number>;
/** 🧒️ What a child process of the pool ends with: the wave is stored by somebody (0), it passed its memory or age and is replaced (75), the record code differs from the wave's (76), it could not open the wave (77) or the supervisor asked it to stop (78). */
export const OWNER_POOL_CHILD_EXIT_V1: Readonly<{
    finished: 0;
    recycled: number;
    revision: 76;
    failed: 77;
    drained: 78;
}>;
