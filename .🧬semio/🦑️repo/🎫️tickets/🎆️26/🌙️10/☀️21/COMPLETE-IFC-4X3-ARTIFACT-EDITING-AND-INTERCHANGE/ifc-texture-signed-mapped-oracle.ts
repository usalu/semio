/** 🏗️ Runs pinned IfcOpenShell EXPRESS verification for the two native mapped textures. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
const generated=resolve(import.meta.dirname,"🗑️generated"),python=process.argv[2];
assert.ok(python);
const pins=["7e456c383411db3e7777c608834bbb20947af3938525db4ebe90db2dbaf8f888","38e5e534e8b750f1b67b3fa15124faadc85a1a6bae7604d05b7be857f4a93e9b"];
const validator=resolve(import.meta.dirname,"ifc-authored-box-ifcopenshell.py"),oracle=resolve(generated,"ifc-python312-oracle");
const outcomes=[];
for(const [index,pin] of pins.entries()){
 const file=resolve(generated,"signed-mapped-oracle","mapped-"+index+".ifc");
 assert.equal(new Bun.CryptoHasher("sha256").update(await Bun.file(file).arrayBuffer()).digest("hex"),pin);
 const child=Bun.spawn(["repo","tools","exec","--light","python","--","-c","import os,sys; os.execv(sys.argv[1], sys.argv[1:])",python,validator,file,oracle],{stdin:"inherit",stdout:"inherit",stderr:"inherit"});
 outcomes.push(await child.exited);
}
console.log(JSON.stringify({pins,outcomes}));
assert.deepEqual(outcomes,[0,0]);
