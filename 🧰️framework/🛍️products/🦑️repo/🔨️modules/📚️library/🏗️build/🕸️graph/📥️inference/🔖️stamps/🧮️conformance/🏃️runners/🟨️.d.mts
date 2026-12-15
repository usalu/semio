/** 🎯️ Evaluates the input precision corpus: the engine on the authored fixtures (globs and glob dialects, command words, JSONC, Cargo package names, dispatchers, every derivation, the program walks, the router, the manager roles, the texts) and the read kinds the derivations exercised. */
export function runInputPrecisionV1({ main, dialects, router }: {
    main: any;
    dialects: any;
    router: any;
}): Promise<{
    cases: Record<string, unknown>;
    covered: {
        read: any[];
    };
}>;
/** 📦️ Evaluates the package manager corpus: the manager of every ecosystem the policy selects, every registered manager with the file names inference consumes, the environment override and its refusals. */
export function runPackageManagersV1({ roles, policy }: {
    roles: any;
    policy: any;
}): Promise<{
    cases: Record<string, unknown>;
    covered: {
        manager: any[];
        ecosystem: any[];
    };
}>;
/** 🗂️ The runners by the name the corpus manifest gives them. */
export const RUNNERS_V1: Readonly<{
    "input-precision": typeof runInputPrecisionV1;
    "package-managers": typeof runPackageManagersV1;
}>;
