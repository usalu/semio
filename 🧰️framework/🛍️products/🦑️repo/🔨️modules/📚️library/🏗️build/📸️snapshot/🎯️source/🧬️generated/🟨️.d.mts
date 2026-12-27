/** 🏷️ The name one generated target family gives to one set of variables. */
export declare const generatedTargetNameV1: (id: string, values: Readonly<Record<string, string>>) => string;
/** 📤️ The declared outputs of one generated target. */
export declare const generatedTargetOutputsV1: (id: string, values: Readonly<Record<string, string>>) => readonly string[];
/** 🔎️ The family of an owner whose name matches one target name. */
export declare function matchGeneratedTargetV1(owner: string, target: string): Readonly<{ id: string; values: Readonly<Record<string, string>>; outputs: readonly string[] }> | undefined;

/** 🧩️ The shared Cargo component target and receipt. */
export declare const generatedCargoComponentTargetV1: Readonly<{name: string; kinds: readonly string[]; crateType: string; output: string}>;
/** 🏷️ Whether Cargo declares a plugin or extension component. */
export declare function hasGeneratedCargoComponentV1(manifest: unknown): boolean;
/** 📦️ Whether Cargo declares the required component library form. */
export declare function hasGeneratedCargoComponentLibraryV1(manifest: unknown): boolean;

export declare const generatedCargoComponentModelTargetV1: Readonly<{name: string; output: string}>;
/** 🎯 Projects the intrinsic model target without granting execution authority. */
export declare function generatedCargoComponentModelArgumentsV1(manifest: unknown, manifestPath: string): readonly string[] | undefined;

export declare const generatedCargoComponentDescribeTargetV1: Readonly<{name:string;driver:string;command:string;profile:string;facet:string}>;
