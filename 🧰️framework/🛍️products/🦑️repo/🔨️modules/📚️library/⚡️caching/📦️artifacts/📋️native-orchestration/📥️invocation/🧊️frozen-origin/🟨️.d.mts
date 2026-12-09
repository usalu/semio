/** 🪞️ Whether `path` is the checkout of the caller: its repository root or the original checkout that root is a snapshot of. */
export function sameCheckoutRootsV1(authority:Readonly<{root:string;original:string}>,path:string):boolean;

/** 🪞️ The same law for an already validated caller record that names `workspaceRoot` and, inside a command snapshot, `originalRoot`. */
export function sameWorkspaceCheckoutV1(caller:Readonly<{workspaceRoot:string;originalRoot?:string}>,path:string):boolean;
/** 🧊️ The original checkout a command snapshot copies, or `undefined`: only the process that issues caller capabilities reads it from the verified receipt of its own environment. */
export function frozenOriginOfV1(candidate:string,environment:Readonly<Record<string,string|undefined>>):string|undefined;
/** 🏠️ The checkout whose machine state and caches a caller uses: its original live checkout inside a command snapshot, else its own workspace. */
export function machineRootOfV1(caller:Readonly<{workspaceRoot:string;originalRoot?:string}>):string;
/** 🪪️ The plain workspace caller of a process born in `root`, naming the original checkout when `root` is a verified command snapshot. */
export function workspaceCallerV1(root:string,environment:Readonly<Record<string,string|undefined>>):Readonly<{workspaceRoot:string;originalRoot?:string}>;
