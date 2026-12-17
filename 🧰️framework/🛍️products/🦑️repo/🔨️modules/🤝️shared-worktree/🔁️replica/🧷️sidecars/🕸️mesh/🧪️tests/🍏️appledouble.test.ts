/** 🍏️ macOS writes AppleDouble companions (`._<name>`) next to files on a network store; the roster reader never counts them as roster rows, so a machine's diagnosis names only real entries.
 * @see ../🟨️.mjs meshReadStoreV1 */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {meshReadStoreV1} from "../🟨️.mjs";

test("an AppleDouble companion in the roster directory is neither a row nor a refused row",()=>{
 const store=mkdtempSync(join(tmpdir(),"mesh-appledouble-")),roster=join(store,"v1","fleet","mesh","roster");
 mkdirSync(roster,{recursive:true});
 writeFileSync(join(roster,"._g1-m07.json"),Buffer.from([0,5,22,7,0,2,0,0]));
 const read=meshReadStoreV1(store);
 expect(read.roster).toEqual([]);
 expect((read.refused??[]).map((row:{file?:string;name?:string})=>row.file??row.name)).not.toContain("._g1-m07.json");
});
