/** 🖼️ Hand-authored palette, problem parameters and pinned pixel relationships. */
import type {BitmapSnapshot,BitmapColor,BitmapPinnedPixel,BitmapRestrictedPixel,BitmapSolver,BitmapHeuristic,BitmapRestartKind} from "../../../🧬️schema/📸️snapshot/🟦️.ts";
import {ArtifactSqliteProjection,artifactSqliteTables,artifactSqliteDocument,artifactSqliteDocumentReference,artifactSqliteInteger,artifactSqliteText,artifactSqliteBoolean,artifactSqliteCheckpoint,artifactSqliteOrderedRowsControlled,type ArtifactSqliteOptions} from "@semio-tech/framework/io/sqlite-snapshot/artifact";
import type {SqliteDatabase,SqliteRow} from "@semio-tech/framework/io/sqlite-snapshot";
export const WFC_BITMAP_SQLITE_SCHEMA=`CREATE TABLE wfc_bitmap_document (id INTEGER PRIMARY KEY, schema_id TEXT NOT NULL, seed TEXT NOT NULL);
CREATE TABLE wfc_bitmap_input (id INTEGER PRIMARY KEY REFERENCES wfc_bitmap_document(id), width INTEGER NOT NULL CHECK(width BETWEEN 0 AND 4294967295), height INTEGER NOT NULL CHECK(height BETWEEN 0 AND 4294967295), palette_indices BLOB NOT NULL);
CREATE TABLE wfc_bitmap_palette (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES wfc_bitmap_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), red INTEGER NOT NULL CHECK(red BETWEEN 0 AND 4294967295), green INTEGER NOT NULL CHECK(green BETWEEN 0 AND 4294967295), blue INTEGER NOT NULL CHECK(blue BETWEEN 0 AND 4294967295), alpha INTEGER NOT NULL CHECK(alpha BETWEEN 0 AND 4294967295));
CREATE TABLE wfc_bitmap_output (id INTEGER PRIMARY KEY REFERENCES wfc_bitmap_document(id), width INTEGER NOT NULL CHECK(width BETWEEN 0 AND 4294967295), height INTEGER NOT NULL CHECK(height BETWEEN 0 AND 4294967295), periodic INTEGER NOT NULL CHECK(periodic IN(0,1)));
CREATE TABLE wfc_bitmap_model (id INTEGER PRIMARY KEY REFERENCES wfc_bitmap_document(id), pattern_size INTEGER NOT NULL CHECK(pattern_size BETWEEN 0 AND 4294967295), symmetry INTEGER NOT NULL CHECK(symmetry BETWEEN 0 AND 4294967295), periodic_input INTEGER NOT NULL CHECK(periodic_input IN(0,1)), ground_palette_index INTEGER CHECK(ground_palette_index BETWEEN 0 AND 4294967295));
CREATE TABLE wfc_bitmap_pin (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES wfc_bitmap_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), x INTEGER NOT NULL CHECK(x BETWEEN 0 AND 4294967295), y INTEGER NOT NULL CHECK(y BETWEEN 0 AND 4294967295), palette_index INTEGER NOT NULL CHECK(palette_index BETWEEN 0 AND 4294967295));
CREATE TABLE wfc_bitmap_restriction (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES wfc_bitmap_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), x INTEGER NOT NULL CHECK(x BETWEEN 0 AND 4294967295), y INTEGER NOT NULL CHECK(y BETWEEN 0 AND 4294967295), palette_index INTEGER NOT NULL CHECK(palette_index BETWEEN 0 AND 4294967295));
CREATE TABLE wfc_bitmap_solver (id INTEGER PRIMARY KEY REFERENCES wfc_bitmap_document(id), heuristic TEXT NOT NULL CHECK(heuristic IN('weighted-entropy','mrv','scanline')), max_backtracks TEXT, restart_kind TEXT NOT NULL CHECK(restart_kind IN('never','fixed','geometric','luby')), restart_base TEXT, restart_factor REAL, max_attempts INTEGER NOT NULL CHECK(max_attempts BETWEEN 1 AND 4294967295));
`;
function identity(row:SqliteRow,count:number):void{if(row.values.length!==count||row.rowid<=0n||artifactSqliteInteger(row,0)!==row.rowid)throw Error("bitmap entity identity or field count differs / Identität oder Feldanzahl eines Bitmap-Eintrags weichen ab");}
function unsigned(value:number):bigint{if(!Number.isInteger(value)||value<0||value>4294967295)throw Error("bitmap scalar exceeds unsigned32 / Bitmap-Wert überschreitet unsigned32");return BigInt(value);}
function word(row:SqliteRow,index:number):number{const n=artifactSqliteInteger(row,index);if(n<0n||n>4294967295n)throw Error("bitmap scalar exceeds unsigned32 / Bitmap-Wert überschreitet unsigned32");return Number(n);}
function pixelBlob(row:SqliteRow):Uint8Array{const value=row.values[3];if(!(value instanceof Uint8Array))throw Error("bitmap indices require owned BLOB / Bitmap-Indizes brauchen einen eigenen BLOB");return value.slice();}
const HEURISTICS:readonly BitmapHeuristic[]=["weighted-entropy","mrv","scanline"];
const RESTART_KINDS:readonly BitmapRestartKind[]=["never","fixed","geometric","luby"];
function u64(value:bigint|null|undefined):string|null{if(value==null)return null;if(typeof value!=="bigint"||value<0n||value>18446744073709551615n)throw Error("bitmap solver scalar exceeds unsigned64 / Löserwert der Bitmap überschreitet unsigned64");return value.toString();}
function u64Option(row:SqliteRow,index:number):bigint|null{if(row.values[index]===null)return null;const text=artifactSqliteText(row,index);if(!/^(0|[1-9][0-9]*)$/.test(text)||text.length>20)throw Error("bitmap solver scalar requires unsigned64 decimal / Löserwert der Bitmap braucht eine unsigned64-Dezimalzahl");const value=BigInt(text);if(value>18446744073709551615n)throw Error("bitmap solver scalar exceeds unsigned64 / Löserwert der Bitmap überschreitet unsigned64");return value;}
function token<T extends string>(row:SqliteRow,index:number,allowed:readonly T[]):T{const text=artifactSqliteText(row,index) as T;if(!allowed.includes(text))throw Error("bitmap solver token differs / Das Löser-Token der Bitmap weicht ab");return text;}
function realOption(row:SqliteRow,index:number):number|null{const value=row.values[index];if(value===null)return null;if(typeof value!=="number")throw Error("bitmap solver factor requires REAL / Der Löserfaktor der Bitmap braucht REAL");return value;}
function attempts(value:number):bigint{if(!Number.isInteger(value)||value<1||value>4294967295)throw Error("bitmap solver attempts leave 1..4294967295 / Die Löserversuche der Bitmap verlassen 1..4294967295");return BigInt(value);}
function flag(value:boolean):bigint{if(typeof value!=="boolean")throw Error("bitmap boolean differs / Bitmap-Wahrheitswert weicht ab");return value?1n:0n;}
function validatedSolverAttempts(solver: BitmapSolver): bigint {
  if (!HEURISTICS.includes(solver.heuristic)) throw Error("bitmap solver heuristic differs / Die Löser-Heuristik der Bitmap weicht ab");
  const { kind, base, factor } = solver.restart;
  if (!RESTART_KINDS.includes(kind)) throw Error("bitmap solver restart kind differs / Die Neustartart des Bitmap-Lösers weicht ab");
  if (kind === "never") {
    if (base != null || factor != null) throw Error("bitmap never restart takes no base or factor / Ohne Neustart braucht die Bitmap weder Basis noch Faktor");
  } else {
    if (base == null || base < 1n) throw Error("bitmap solver restart needs a base of at least 1 / Der Löser-Neustart der Bitmap braucht eine Basis von mindestens 1");
    if (kind === "geometric") {
      if (factor == null || !Number.isFinite(factor) || factor <= 1) throw Error("bitmap geometric restart needs a finite factor above 1 / Der geometrische Neustart der Bitmap braucht einen endlichen Faktor über 1");
    } else if (factor != null) {
      throw Error("bitmap fixed and luby restarts take no factor / Feste und Luby-Neustarts der Bitmap haben keinen Faktor");
    }
  }
  return attempts(solver.maxAttempts);
}

/** 📤️ Keeps the owned palette index bytes and all ordered problem entities. */
export async function bitmapSnapshotToSqliteDatabase(s:BitmapSnapshot,options:ArtifactSqliteOptions={}):Promise<SqliteDatabase>{
 const v=s.solver;
 const maxAttempts=validatedSolverAttempts(v);
 const p=await ArtifactSqliteProjection.create(WFC_BITMAP_SQLITE_SCHEMA,options);p.checkRowsAdditional(5+s.input.palette.length+s.pinned.length+s.restricted.length);
 if(typeof s.seed!=="bigint"||s.seed<0n||s.seed>18446744073709551615n)throw Error("bitmap seed exceeds unsigned64 / Der Bitmap-Seed überschreitet unsigned64");
 await p.insert("wfc_bitmap_document",[s.schema,s.seed.toString()],1n);
 await p.insert("wfc_bitmap_input",[unsigned(s.input.width),unsigned(s.input.height),s.input.pixels],1n);
 await p.insert("wfc_bitmap_output",[unsigned(s.output.width),unsigned(s.output.height),flag(s.output.periodic)],1n);
 await p.insert("wfc_bitmap_model",[unsigned(s.model.patternSize),unsigned(s.model.symmetry),flag(s.model.periodicInput),s.model.ground==null?null:unsigned(s.model.ground)],1n);
 await p.insert("wfc_bitmap_solver",[v.heuristic,u64(v.maxBacktracks),v.restart.kind,u64(v.restart.base),v.restart.factor??null,maxAttempts],1n);
 for(let i=0;i<s.input.palette.length;i++){const c=s.input.palette[i]!;await p.insert("wfc_bitmap_palette",[1n,BigInt(i),unsigned(c.r),unsigned(c.g),unsigned(c.b),unsigned(c.a)]);}
 for(let i=0;i<s.pinned.length;i++){const c=s.pinned[i]!;await p.insert("wfc_bitmap_pin",[1n,BigInt(i),unsigned(c.x),unsigned(c.y),unsigned(c.color)]);}
 for(let i=0;i<s.restricted.length;i++){const c=s.restricted[i]!;await p.insert("wfc_bitmap_restriction",[1n,BigInt(i),unsigned(c.x),unsigned(c.y),unsigned(c.color)]);}
 return p.finish();
}
/** 📥️ Checks ownership, scalar widths and contiguous source order before reconstructing. */
export async function bitmapSnapshotFromSqliteDatabase(d:SqliteDatabase,options:ArtifactSqliteOptions={}):Promise<BitmapSnapshot>{
 const [documents,inputs,palettes,outputs,models,pins,restrictions,solvers]=await artifactSqliteTables(d,WFC_BITMAP_SQLITE_SCHEMA,options);
 const document=artifactSqliteDocument(documents!),input=artifactSqliteDocument(inputs!),output=artifactSqliteDocument(outputs!),model=artifactSqliteDocument(models!),solverRow=artifactSqliteDocument(solvers!);identity(document,3);identity(input,4);identity(output,4);identity(model,5);identity(solverRow,7);
 const seedText=artifactSqliteText(document,2);if(!/^(0|[1-9][0-9]*)$/.test(seedText)||seedText.length>20)throw Error("bitmap seed requires unsigned64 decimal / Der Bitmap-Seed braucht eine unsigned64-Dezimalzahl");const seed=BigInt(seedText);if(seed>18446744073709551615n)throw Error("bitmap seed exceeds unsigned64 / Der Bitmap-Seed überschreitet unsigned64");
 const palette:BitmapColor[]=[],pinned:BitmapPinnedPixel[]=[],restricted:BitmapRestrictedPixel[]=[];let count=0;const ids=new Set<bigint>();
 for(const row of await artifactSqliteOrderedRowsControlled(palettes!,2,options)){identity(row,7);artifactSqliteDocumentReference(row,1);if(ids.has(row.rowid))throw Error("duplicate bitmap palette identity / Doppelte Kennung in der Bitmap-Palette");ids.add(row.rowid);palette.push({r:word(row,3),g:word(row,4),b:word(row,5),a:word(row,6)});if(++count%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",count,0);}
 ids.clear();for(const row of await artifactSqliteOrderedRowsControlled(pins!,2,options)){identity(row,6);artifactSqliteDocumentReference(row,1);if(ids.has(row.rowid))throw Error("duplicate bitmap pin identity / Doppelte Kennung einer Bitmap-Anheftung");ids.add(row.rowid);pinned.push({x:word(row,3),y:word(row,4),color:word(row,5)});if(++count%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",count,0);}
 ids.clear();for(const row of await artifactSqliteOrderedRowsControlled(restrictions!,2,options)){identity(row,6);artifactSqliteDocumentReference(row,1);if(ids.has(row.rowid))throw Error("duplicate bitmap restriction identity / Doppelte Kennung einer Bitmap-Einschränkung");ids.add(row.rowid);restricted.push({x:word(row,3),y:word(row,4),color:word(row,5)});if(++count%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",count,0);}
 await artifactSqliteCheckpoint(options,"reconstructSnapshot",count,count);
 const solver:BitmapSolver={heuristic:token(solverRow,1,HEURISTICS),maxBacktracks:u64Option(solverRow,2),restart:{kind:token(solverRow,3,RESTART_KINDS),base:u64Option(solverRow,4),factor:realOption(solverRow,5)},maxAttempts:word(solverRow,6)};
 validatedSolverAttempts(solver);
 return{schema:artifactSqliteText(document,1),seed,solver,input:{width:word(input,1),height:word(input,2),pixels:pixelBlob(input),palette},output:{width:word(output,1),height:word(output,2),periodic:artifactSqliteBoolean(output,3)},model:{patternSize:word(model,1),symmetry:word(model,2),periodicInput:artifactSqliteBoolean(model,3),ground:model.values[4]===null?null:word(model,4)},pinned,restricted};
}
