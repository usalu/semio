#!/bin/zsh
export SEMIO_REPO_SELF_REINSTALL=off
# Tries healer-pause.py on an invented store root; the healer's own lease functions, taken as text from live (the healer program itself is not loaded), must answer `held`.
T="${0:A:h}"; R=$(mktemp -d); H="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs"
B=~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun; P=(python3 -I "$T/healer-pause.py" --store "$R")
cat > "$R/ask.mjs" <<'J'
import {readFileSync,existsSync,mkdirSync,writeFileSync,renameSync} from "node:fs";import {join,dirname} from "node:path";import {randomBytes} from "node:crypto";
const [,,file,root,peer,at]=process.argv,text=readFileSync(file,"utf8"),cut=(from,to)=>{const i=text.indexOf(from);if(i<0)throw Error("not found: "+from);return text.slice(i,text.indexOf(to,i)+to.length).replace(/^export /u,"");};
const code=cut("export const healLeaseVerdictV1=",";\n")+cut("export async function healAcquireLeaseV1(","\n}\n"),healStorePathsV1=r=>({lease:p=>join(r,"v1","fleet","heal","leases",`${p}.json`)}),readJson=f=>{try{return JSON.parse(readFileSync(f,"utf8"));}catch{return undefined;}},sleep=ms=>new Promise(d=>setTimeout(d,ms)),writeAtomic=(f,t)=>{writeFileSync(f+".t",t);renameSync(f+".t",f);};
const acquire=new Function("readJson","existsSync","mkdirSync","writeFileSync","writeAtomic","dirname","randomBytes","sleep","healStorePathsV1","healPolicyV1",code+";return healAcquireLeaseV1;")(readJson,existsSync,mkdirSync,writeFileSync,writeAtomic,dirname,randomBytes,sleep,healStorePathsV1,{leaseMilliseconds:1200000});
console.log(JSON.stringify(await acquire(root,peer,"g1-m08","rebaseline",Date.now()+Number(at??0),undefined,5)));
J
ask() { "$B" "$R/ask.mjs" "$H" "$R" $@; }; bad=0; ok() { if [[ "$2" == *"$3"* ]]; then echo "ok   $1"; else echo "RED  $1: $2"; bad=1; fi; }
ok "dry run writes nothing" "$($P apply 2 g1-m01 | tail -1)$(ls "$R/v1" 2>&1)" "No such file"
$P apply 2 g1-m01 g1-m02 --write > /dev/null
ok "a healer is held off" "$(ask g1-m01)" '"ok":false,"holder":"paused-by-the-user"'
ok "another machine is free" "$(ask g1-m09)" '"ok":true'
ok "a healer's running lease is left alone" "$($P apply 2 g1-m09 --write)" "LEFT ALONE: g1-m08"
ok "after its time the healer acts again" "$(ask g1-m02 7300000)" '"ok":true'
$P release > /dev/null; ok "release frees ours" "$(ask g1-m01)" '"ok":true'
ok "release leaves foreign ones" "$($P show)" "g1-m09 g1-m08 rebaseline"
ok "more than 12 hours is refused" "$($P apply 13 g1-m01 --write 2>&1)" "at most 12"
rm -rf "$R"; echo "exit $bad"; exit $bad
