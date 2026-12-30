/** ✋️ The deliberate hold of the store compaction: while it stands, nothing removes contents, journal parts or snapshots. It is read from the shared tree at every run, never from a sealed copy, and anything but a readable release holds.
 * @see ./🧬️schema/🔣️.json
 * @see ./🔣️.json the switch */
import {readFileSync} from "node:fs";
import {join} from "node:path";

/** 📍️ The switch below a worktree. */
export const COMPACTION_HOLD_PATH_V1="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗜️compaction/✋️hold/🔣️.json";
/** 🚪️ How a held run ends: neither done nor failed. */
export const COMPACTION_HELD_EXIT_V1=79;
/** 🪧️ A standing hold in both languages; `since` is `null` when the switch states none. */
export type CompactionHoldV1=Readonly<{since:string|null;line:string}>;

type Switch=Readonly<{version?:unknown;held?:unknown;since?:unknown;reason?:Readonly<{en?:unknown;de?:unknown}>}>;
const text=(value:unknown):value is string=>typeof value==="string"&&value!=="";

/** ⚖️ Judges the text of the switch: `undefined` releases, everything else holds. */
export function judgeCompactionHoldV1(source:string|undefined):CompactionHoldV1|undefined{
 let found:Switch|null=null;
 try{found=JSON.parse(source??"") as Switch|null;}catch{}
 const since=found?.since,en=found?.reason?.en,de=found?.reason?.de,stated=found?.version===1&&typeof found.held==="boolean"&&text(since)&&/^\d{4}-\d{2}-\d{2}$/u.test(since)&&text(en)&&text(de);
 if(!stated)return {since:null,line:`The compaction is held: ${COMPACTION_HOLD_PATH_V1} is missing or not readable as a release. Nothing was removed. / Die Verdichtung ist angehalten: ${COMPACTION_HOLD_PATH_V1} fehlt oder ist nicht als Freigabe lesbar. Es wurde nichts entfernt.`};
 return found!.held===false?undefined:{since:since as string,line:`The compaction is held since ${since}: ${en} Nothing was removed. / Die Verdichtung ist seit ${since} angehalten: ${de} Es wurde nichts entfernt.`};
}

/** 👓️ The hold of a worktree; without one there is no release. */
export function compactionHoldV1(worktree:string|undefined):CompactionHoldV1|undefined{
 let source:string|undefined;
 try{source=worktree===undefined?undefined:readFileSync(join(worktree,...COMPACTION_HOLD_PATH_V1.split("/")),"utf8");}catch{}
 return judgeCompactionHoldV1(source);
}

/** 🛑️ Thrown by the removing functions before they touch the store. */
export class CompactionHeldV1 extends Error{}

/** 🛂️ Passes only a released worktree. */
export function requireCompactionReleasedV1(worktree:string|undefined):void{
 const hold=compactionHoldV1(worktree);
 if(hold!==undefined)throw new CompactionHeldV1(hold.line);
}
