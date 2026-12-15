/** 📋 Graph port over graph.json. */
export function createGraphPort({ root, scanBinary, threads }: {
    root: any;
    scanBinary: any;
    threads?: number;
}): {
    load(): Promise<any>;
    environmentDigest(): Promise<string>;
    listing({ exclude, filter }: {
        exclude: any;
        filter: any;
    }): Promise<{
        directories: any;
        members: any;
    }>;
};
/** ▶ Execution port that spawns the fake tool and reports the spawn instant. */
export function createExecutionPort({ tool, stampDirectory, workMs }: {
    tool: any;
    stampDirectory: any;
    workMs?: number;
}): {
    run({ id, command, owner, cwd, env, signal, onSpawn, onOutput }: {
        id: any;
        command: any;
        owner: any;
        cwd: any;
        env: any;
        signal: any;
        onSpawn: any;
        onOutput: any;
    }): Promise<any>;
};
/** 📌 Custody mock: acquire costs `acquireMs` (the cited image/lease open), release is free. */
export function createCustodyPort({ acquireMs }?: {
    acquireMs?: number;
}): {
    acquire(): Promise<void>;
    release(): Promise<void>;
    held: () => boolean;
    stats: {
        acquired: number;
        released: number;
    };
};
/** 🛑 Lifecycle fixtures deliberately have no execution capability. */
export function createLifecycleExecutionPortV1(): {
    run(): Promise<never>;
};
