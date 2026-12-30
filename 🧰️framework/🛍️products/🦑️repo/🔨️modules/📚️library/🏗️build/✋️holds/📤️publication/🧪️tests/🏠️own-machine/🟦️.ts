/** 🏠️ Contract: on a machine of the fleet the question of the bootstrap scripts, asked for the checkout this machine really synchronizes, agrees with the hold file there. It runs on the hub and, through `repo fleet run --on <worker> test-file`, on exactly one worker; it asks only and starts no install. A machine without an entry record is skipped.
 * @see ../../⌨️command/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,readFileSync} from "node:fs";
import {userInfo} from "node:os";
import {join} from "node:path";
import {INSTALL_BY_HAND_WORD_V1,installRefusedV1} from "../../🟦️.ts";

const home=userInfo().homedir,entries=[["Library","Application Support"],[".local","share"],["AppData","Local"]].map(parts=>join(home,...parts,"semio","fleet","entry","entry.json"));
const json=(path:string):any=>JSON.parse(readFileSync(path,"utf8")),entry=entries.find(existsSync),root=entry===undefined?undefined:json(entry).worktree as string|undefined;

test.skipIf(root===undefined||!existsSync(root))("the question for the checkout of this machine agrees with its hold file and starts nothing",()=>{
 const checkout=root!,holds=json(join(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🔣️holds.json")).holds as Record<string,{released:readonly string[]}>,origin=json(join(checkout,".cache/f/machine.json")).originId as string;
 const held=["native","self-reinstall"].some(name=>!holds[name]!.released.includes(origin));
 const ask=(...words:string[]):boolean=>{try{return installRefusedV1(checkout,true,words,()=>{},{});}catch(error){expect((error as Error).message).toContain(INSTALL_BY_HAND_WORD_V1);return true;}};
 expect([origin,ask()]).toEqual([origin,held]);
 const command=spawnSync("node",[join(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/📤️publication/⌨️command/🟦️.ts"),checkout],{encoding:"utf8",timeout:30_000});
 console.log(`[own machine] ${origin}: ${held?"held":"released"}; the question of the bootstrap script ends with ${command.status}`);
 expect([origin,command.status],command.stderr).toEqual([origin,held?1:0]);
});
