/** 🧩️ The relative non-JSON imports of the gate program, with `/` separators. */
export function gateCompanionsV1(program: string): string[];
/** 🧩️ The whole transitive relative import closure of the gate, inside the mesh directory. */
export function gateClosureV1(program: string, read: (path: string) => string): string[];
/** 📖️ The companions of the gate program of `source`: path and text of every file of its closure. */
export function gateClosureRowsV1(source: string, program: string): Array<Readonly<{ path: string; text: string }>>;
/** 📦️ Installs the companions beside the gate by staging and atomic renames. */
export function installGateClosureV1(directory: string, rows: ReadonlyArray<Readonly<{ path: string; text: string }>>): void;
/** 📍️ The file of this module, which the boot program installs beside itself so that its own import of the module resolves where it runs. */
export const gateClosureFileV1: string;

/** 🩹️ Gives the gate of `directory` the companions of its import closure that it lacks, from the synced tree `source`. */
export const healGateClosureV1:(input:{directory:string;source:string})=>{action:"healed"|"current"|"absent"|"same"|"source-incomplete";installed:string[]};
