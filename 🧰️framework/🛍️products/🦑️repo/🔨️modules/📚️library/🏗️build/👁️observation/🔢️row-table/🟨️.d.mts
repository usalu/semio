/** 🔤️ The text identity of one fact inside an observation row. */
export function factKeyV1(fact:unknown):string;
/** 🧺️ Retains the first row of each exact kind, path and fact in capture order. */
export function distinctObservationRowsV1<Row extends{readonly kind:string;readonly path:string;readonly fact:unknown}>(...captures:Iterable<Row>[]):Row[];
/** 🧶️ A table of texts: equal texts are one string and one number, dense from zero until `clear()`. */
export type StringTableV1=Readonly<{id(text:string):number;text(id:number):string;size():number;characters():number;clear():void}>;
/** 🏗️ Creates a table of texts. */
export function createStringTableV1():StringTableV1;
/** 🗜️ A table of texts kept as UTF-8 bytes in one arena: no string object stays alive, `text(id)` decodes a fresh string. */
export type ArenaStringTableV1=StringTableV1&Readonly<{bytes():number}>;
/** 🗜️ Creates the arena table of texts. */
export function createArenaStringTableV1():ArenaStringTableV1;
/** 🔢️ The compact store of canonical observation rows (string table plus typed-array columns): equal rows share one number, a row object is a weakly kept view made on demand, numbers are never reused. */
export type RowTableV1<Row extends{kind:string;path:string;fact:unknown}>=Readonly<{
 /** 🗺️ The row alive for an equal fact, else the row `make(path)` returns, where `path` is the shared instance of the path text. */
 canonical(kind:string,path:string,fact:unknown,make:(path:string)=>Row):Row;
 /** 📊️ The number of a row: that of its canonical row. */
 id(row:Row):number;
 /** 🪄️ The live canonical row of a number, or a row made from the columns; undefined for a number of a cleared store. */
 row(id:number):Row|undefined;
 /** 🧬️ A row made from the columns whether or not a canonical row is alive. */
 materialize(id:number):Row|undefined;
 /** 🗜️ The number of a row made of these columns, interned without any weak view or pool slot: the store of a table that never clears holds nothing but columns and texts. */
 put(kind:string,path:string,fact:unknown):number;
 /** 🗜️ A fresh row made from the columns, its nested analysis rows fresh too and no weak view kept; undefined for a number of a cleared store. */
 unpack(id:number):Row|undefined;
 /** 🗜️ The kind text of a number without making the row. */
 kindOf(id:number):string|undefined;
 /** 🗜️ The path text of a number without making the row. */
 pathOf(id:number):string|undefined;
 /** 📦️ The rows held by the columns. */
 size():number;
 /** 📏️ The rows, strings, characters and the estimated bytes of the store. */
 stats():Readonly<{rows:number;strings:number;characters:number;bytes:number}>;
 /** 🧹️ Empties the storage; numbers keep counting. */
 clear():void;
}>;
/** 🏗️ Creates the compact row store; over `maximumRows` or `maximumCharacters` it empties itself before the next row. */
export function createRowTableV1<Row extends{kind:string;path:string;fact:unknown}=any>(options?:{maximumRows?:number;maximumCharacters?:number;strings?:StringTableV1;hash?:(kind:number,path:number,shape:number,reference:number)=>number}):RowTableV1<Row>;
/** 🪢️ A weak pool of observation rows: equal rows are one live instance and nothing is held that a live row does not hold. */
export type RowPoolV1<Row extends{kind:string;path:string;fact:unknown}>=Readonly<{
 /** 🗺️ The live instance equal to `row`, which becomes the instance when none is alive; the rows an analysis row nests are shared in place first. */
 share(row:Row):Row;
 /** 🧺️ Replaces every row of `rows` by its shared instance in place and answers the same array. */
 rows(rows:Row[]):Row[];
 /** 📦️ The keys of the rows that may still be alive. */
 size():number;
}>;
/** 🏗️ Creates the weak row pool. */
export function createRowPoolV1<Row extends{kind:string;path:string;fact:unknown}=any>(options?:{hash?:(identity:string)=>number}):RowPoolV1<Row>;

type AuthorityObservationV1=Readonly<{kind:string;path:string;fact?:unknown}>;
export function encodeAuthorityObservationsV1(observations:readonly AuthorityObservationV1[],maximumBytes:number,check?:()=>void):string;
export function createAuthorityObservationReaderV1(kinds:readonly string[]):(entry:unknown)=>"root"|"record";
export function decodeAuthorityObservationsV1(observations:unknown,kinds:readonly string[],check?:()=>void):AuthorityObservationV1[];
