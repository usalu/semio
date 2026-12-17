import type {ToolRunV1} from "../🔏️identity/🟨️.mjs";
export function hostPathsV1(home?:string):{directory:string;app:string;executable:string;digest:string};
export function hostProgramV1(program:readonly string[],home?:string):string[];
export function isHostExecutableV1(path:unknown):boolean;
export function hostDigestV1(requirement:string):string;
export function ensureHostV1(options?:{home?:string;platform?:string;environment?:Record<string,string|undefined>;run?:ToolRunV1}):Promise<{state:"built"|"unchanged";app:string;executable:string;requirement:string}|{state:"unsupported"}|{state:"failed";reason:string}>;
