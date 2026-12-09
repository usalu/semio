import{sealedTreesCoherentV1}from"../🔀️partition/🟦️.ts";
import type {SealedPolicyV1,SealedTreeV1} from "../🟦️.ts";

/** 📏️ The facts a load budget is measured from: how long the last promoted candidate of this entry took to load (`null` when none was measured), the one-minute load average of the host (`null` where the host has none) and its cores. */
export type SealedBudgetFactsV1=Readonly<{baselineMilliseconds:number|null;load:number|null;cores:number}>;

/** 🌡️ How much a busy host stretches every time budget, in basis points: the load per core, never below one (an idle host asks no more than its measure) and never above the policy maximum (a host that is hopelessly overloaded is not waited for without end). Integer arithmetic only, so every language computes the same number. Pure.
 * @see ./🧪️tests/🐍️.py */
export function sealedStretchBasisPointsV1(facts:Pick<SealedBudgetFactsV1,"load"|"cores">,policy:SealedPolicyV1):number{
 if(facts.load===null||!Number.isFinite(facts.load)||facts.load<=0)return 10000;
 const loadPermille=Math.round(facts.load*1000),perCore=Math.floor(loadPermille*10/Math.max(1,Math.floor(facts.cores)));
 return Math.min(policy.check.loadStretchMaximumBasisPoints,Math.max(10000,perCore));
}

/** ⏳️ The time a candidate may take to load and answer its check: the larger of the floor and the multiple of the load time its predecessor measured, stretched by the load of the host and never above the ceiling, so a slow host that loads in three minutes is waited for and a hang is still cut off. Pure.
 * @see ./🧪️tests/🐍️.py */
export function sealedLoadBudgetMillisecondsV1(facts:SealedBudgetFactsV1,policy:SealedPolicyV1):number{
 const {floorMilliseconds,ceilingMilliseconds,baselineMultiplierBasisPoints}=policy.check;
 const measured=facts.baselineMilliseconds===null?0:Math.ceil(facts.baselineMilliseconds*baselineMultiplierBasisPoints/10000);
 return Math.min(ceilingMilliseconds,Math.ceil(Math.max(floorMilliseconds,measured)*sealedStretchBasisPointsV1(facts,policy)/10000));
}

/** 🩺️ The time one self-check command may take: its declared time stretched by the load of the host, never above the ceiling. Pure.
 * @see ./🧪️tests/🐍️.py */
export const sealedCommandBudgetMillisecondsV1=(facts:Pick<SealedBudgetFactsV1,"load"|"cores">,policy:SealedPolicyV1):number=>Math.min(policy.check.ceilingMilliseconds,Math.ceil(policy.check.commandMilliseconds*sealedStretchBasisPointsV1(facts,policy)/10000));

/** 🧪️ The command a promotion must run against its candidate before the candidate goes live: the arguments of a start whose first operation (after `repo` and the leading words) is a test operation of the policy (`promotion.verify.operations`), `undefined` for every other start. Pure.
 * @see ./🧪️tests/🐍️.py */
export function sealedVerifyCommandV1(argv:readonly string[],policy:SealedPolicyV1):readonly string[]|undefined{
 const words=argv.filter(token=>!token.startsWith("-")),first=words.find(token=>!policy.leadingWords.includes(token));
 return first!==undefined&&policy.promotion.verify.operations.includes(first)?argv:undefined;
}

/** 🏷️ How one staged entry ended: staged (a candidate waits for its commit), already current, or the reason it cannot be promoted. */
export type SealedStageOutcomeV1="staged"|"current"|"blocked"|"unstable"|"lock-timeout";
/** 🧾️ How the verification of the candidate group ended: not required, not run (an entry was refused), or the exit status of the suites. */
export type SealedVerificationV1=Readonly<{required:boolean;ran:boolean;exitCode:number|null}>;
/** ⚖️ The reason a promotion commits or rolls back. */
export type SealedVerdictReasonV1="green"|"nothing-staged"|"blocked"|"unstable"|"lock-timeout"|"commit-lock-missing"|"moved"|"group-failed"|"commit-failed"|"tests-failed"|"tests-not-run";
/** 🧯️ The reasons a commit that began can still fail, each its own condition: the lock of an entry was not obtained at the commit, a peer moved the pointer after the candidate was staged, the group admission failed or threw, the commit itself threw. */
export type SealedCommitFailureV1="commit-lock-missing"|"moved"|"group-failed"|"commit-failed";

/** ⚖️ Decides whether the staged entries go live: only when no entry is refused and, when verification is required, the suites ran and ended with status 0 (a promotion with nothing staged commits nothing and succeeds). Anything else rolls the whole promotion back: no pointer moves. Pure.
 * @see ./🧪️tests/🐍️.py */
export function sealedCommitVerdictV1(entries:readonly SealedStageOutcomeV1[],verification:SealedVerificationV1):Readonly<{action:"commit"|"rollback";reason:SealedVerdictReasonV1}>{
 for(const refusal of ["blocked","unstable","lock-timeout"] as const)if(entries.includes(refusal))return {action:"rollback",reason:refusal};
 if(verification.required){
  if(!verification.ran||verification.exitCode===null)return {action:"rollback",reason:"tests-not-run"};
  if(verification.exitCode!==0)return {action:"rollback",reason:"tests-failed"};
 }
 return {action:"commit",reason:entries.includes("staged")?"green":"nothing-staged"};
}

/** 📝️ The line a promotion appends to the promotion record of an entry: what was tested against which candidate and how it ended, so the record says what a live snapshot has passed. */
export type SealedTestedRecordV1=Readonly<{atMs:number;digest:string;verdict:"commit"|"rollback";reason:SealedVerdictReasonV1;tested:Readonly<{command:readonly string[];exitCode:number|null;milliseconds:number}>|null;entries:readonly Readonly<{entry:string;digest:string;outcome:SealedStageOutcomeV1}>[]}>;

/** 🧯️ The reason a commit that did not end `promoted` names: `no-lock` is a lock that was not obtained, `moved` a peer that promoted after the staging, anything else a commit that failed. Pure.
 * @see ./🧪️tests/🐍️.py */
export const sealedCommitFailureOfV1=(status:string):SealedCommitFailureV1=>status==="no-lock"?"commit-lock-missing":status==="moved"?"moved":"commit-failed";

/** 🏷️ The key of the bilingual text of a rollback: `rolledBack` and the reason in Pascal case (`moved` is `rolledBackMoved`, `lock-timeout` is `rolledBackLockTimeout`). Pure.
 * @see ./🧪️tests/🐍️.py */
export const sealedRollbackTextKeyV1=(reason:SealedVerdictReasonV1):string=>"rolledBack"+reason.split("-").map(word=>word.charAt(0).toUpperCase()+word.slice(1)).join("");

/** 🌳️ Whether two captures hold the same files (path and content digest, whatever the order and the stamps): the tree a peer promoted is the tree that was tested. Pure.
 * @see ./🧪️tests/🐍️.py */
export const sealedTreesEqualV1=(left:readonly(readonly[path:string,sha256:string])[],right:readonly(readonly[path:string,sha256:string])[]):boolean=>{
 const key=(rows:readonly(readonly[string,string])[])=>rows.map(row=>row[0]+"\0"+row[1]).sort().join("\n");
 return left.length===right.length&&key(left)===key(right);
};

/** 🧭️ The kernels whose captured tree disagrees with the tree of the door wherever the two overlap (the first row is the door): a candidate group of captures taken minutes apart on a live tree is only usable when every capture agrees with the door, so exactly these entries are captured again (with the door last) until the group is coherent, instead of the whole group being refused because a file changed between two captures. A row without a tree agrees with everything.
 * @see ./🧪️tests/🐍️.py */
export function sealedConflictingKernelsV1(rows:readonly Readonly<{entry:string;tree:SealedTreeV1|undefined}>[]):readonly string[]{
 const door=rows[0]?.tree;if(door===undefined)return[];
 return rows.slice(1).filter(row=>row.tree!==undefined&&!sealedTreesCoherentV1(door,row.tree)).map(row=>row.entry);
}

/** 🔁️ What a commit does when the pointer no longer names the snapshot the candidate was staged against: `already` when the pointer names the candidate itself (a peer committed the same snapshot: nothing to move), `restage` when the tree the pointer names equals the tree that was tested (the candidate is linked once more behind the new pointer and committed, once), `refuse` (`moved`) otherwise. Pure.
 * @see ./🧪️tests/🐍️.py */
export const sealedMovedActionV1=(facts:Readonly<{currentDigest:string|null;stagedDigest:string;treesEqual:boolean}>):"already"|"restage"|"refuse"=>facts.currentDigest!==null&&facts.currentDigest===facts.stagedDigest?"already":facts.currentDigest!==null&&facts.treesEqual?"restage":"refuse";
