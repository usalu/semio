/** 🏷️ The name one generated target family gives to one set of variables. */
export declare const generatedTargetNameV1: (id: string, values: Readonly<Record<string, string>>) => string;
/** 📤️ The declared outputs of one generated target. */
export declare const generatedTargetOutputsV1: (id: string, values: Readonly<Record<string, string>>) => readonly string[];
/** 🔎️ The family of an owner whose name matches one target name. */
export declare function matchGeneratedTargetV1(owner: string, target: string): Readonly<{ id: string; values: Readonly<Record<string, string>>; outputs: readonly string[] }> | undefined;
