/** 🚚️ Builds the launch arguments of an immutable content-addressed loader file and its original operands, independent of the loader size. */
export function capturedLoaderArgumentsV1(loader:string,args:readonly string[],directory?:string):string[];

/** 📏️ Checks the conservative UTF-16 command-line length against the authored Windows limit. */
export function capturedCommandLineFitsV1(command:string,args:readonly string[],maximum?:number):boolean;

/** 🚚️ The program arguments that start an immutable loader file; its operands follow them. */
export function capturedLoaderPrefixV1(loader:string,directory?:string):string[];

/** 🔎️ Whether a loader reads the file transport (it names its own content-addressed file through `process.argv[1]` and never an evaluated command line). */
export function capturedLoaderTransportHoldsV1(loader:unknown):boolean;
