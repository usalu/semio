
import {createHash} from "node:crypto";
import {mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";

const [latestName, latestDigest] = Bun.argv.slice(2);
if (!/^bim-canonical-[0-9]+\.json$/.test(latestName??"") || !/^[a-f0-9]{64}$/.test(latestDigest??"")) throw Error("Provide an exact canonical source index");
const generated=join(import.meta.dir,"🗑️generated");
const sha=bytes=>createHash("sha256").update(bytes).digest("hex");
const verified=(file,digest)=>{const bytes=readFileSync(file);if(sha(bytes)!==digest)throw Error("Changed source receipt: "+file);return bytes;};
const read=(file,digest)=>JSON.parse(verified(file,digest));
const prior=read(join(generated,"bim-canonical-1327.json"),"741bbf9c29105c95656df06a5148f880d9aacb63bc7e450847b6f292abf71e91");
const next=read(join(generated,latestName),latestDigest);
if(JSON.stringify(prior.parent)!==JSON.stringify(next.parent)||JSON.stringify(prior.deltas)!==JSON.stringify(next.deltas.slice(0,prior.deltas.length))) {
    throw Error("Latest source is not an authenticated extension of the settlement cut");
}
for(const [name,digest] of next.deltas.slice(prior.deltas.length)) {
    const rows=read(join(generated,name,"updates.json"),digest);
    if(rows.some(([path])=>/\/Cargo\.(toml|lock)$/.test(path)))throw Error("A Cargo input changed after the recorded settlement");
}
const packages=join(generated,"bim-build-1327");
const inventory=read(join(packages,"inventory.json"),"3d60e3290c17e3b96d265f94a13a40a2f2c0bf3de3caf2211a06e710e222c783");
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock";
const [,live,issued]=inventory.find(([relative])=>relative===path);
const actual="6bb876cc63544d5817fc1259cefd9f58b37f6fb368abe29817f6b367ab894a5b";
verified(path,live);
verified(join(packages,"objects",issued),issued);
const settled=verified(join(generated,"bim-native-settled-"+actual.slice(0,20)+".lock"),actual);
if(Bun.TOML.parse(settled.toString()).package.length!==1024)throw Error("Unexpected native lock settlement");
const delta=read(join(generated,"house-bim-reconciled-native-lock-edges-delta","updates.json"),"10292d920f8be01838d38ad2c043b0e228c90db8ead419960b05c3ef75c29011");
const [,sourceBase,,checkpoint]=delta.find(([relative])=>relative===path);
if(checkpoint!==issued)throw Error("Canonical and build checkpoint disagree");
const name="house-bim-native-managed-lock-settlement-verified-delta";
const output=join(generated,name);
const manifest=JSON.stringify([[path,sourceBase,issued,actual]],null,2)+"\n";
mkdirSync(output);
mkdirSync(join(output,"objects"));
writeFileSync(join(output,"objects",actual),settled,{flag:"wx"});
writeFileSync(join(output,"updates.json"),manifest,{flag:"wx"});
console.log(JSON.stringify({name,digest:sha(manifest),verifiedSource:latestDigest,settledLock:actual,finishingRun:"20261213T132902129Z-52590-e83t9j"}));
