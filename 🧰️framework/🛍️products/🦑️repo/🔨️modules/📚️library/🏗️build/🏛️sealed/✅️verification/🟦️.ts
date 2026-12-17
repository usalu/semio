import type {SealedBlockedLocationV1} from "../📊️status/blocked.ts";
import type {SealedPolicyV1} from "../🟦️.ts";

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

/** 🧪️ The command a promotion must run against its candidate before the candidate goes live: the arguments of a start whose first operation (after `repo` and the leading words) is a test operation of the policy (`promotion.verify.operations`) and that names at least one target after it (a bare `test-file` names no suite, so it is refused with status 2 and can never be a green verdict), `undefined` for every other start. Pure.
 * @see ./🧪️tests/🐍️.py */
export function sealedVerifyCommandV1(argv:readonly string[],policy:SealedPolicyV1):readonly string[]|undefined{
 const words=argv.filter(token=>!token.startsWith("-")),first=words.find(token=>!policy.leadingWords.includes(token));
 return first!==undefined&&policy.promotion.verify.operations.includes(first)&&words.indexOf(first)<words.length-1?argv:undefined;
}

/** 🏷️ How one staged entry ended: staged (a candidate waits for its commit), already current, or the reason it cannot be promoted. */
export type SealedStageOutcomeV1="staged"|"current"|"blocked"|"unstable"|"lock-timeout"|"load-timeout";
/** 🧯️ Why the suites could not run against the candidate: the `stage` that stopped it (`candidate-group` a group that cannot be used here, `candidate-loader` a loader that does not load, `spawn`, `timeout` or `exited-before-start` of the candidate door), the `kind` (`trees-incoherent`, `receipt-missing`, `snapshot-missing`, `loader-missing`, `exit 1`, `signal SIGKILL`, `Error`, `none`) and the first `line` that names the culprit (an entry and the first path two captures disagree on, or the first error line of the door). */
export type SealedNotRunV1=Readonly<{stage:"candidate-group"|"candidate-loader"|"spawn"|"timeout"|"exited-before-start";kind:string;line:string}>;
/** 🩹️ Whether a group fault is a lost artifact of one entry (a peer rolled back the same content-addressed digest, or a collection removed it) that staging the entry again produces anew; two captures that disagree on a tree are not.
 * @see ./🏃️promote/🟦️.ts */
export const sealedRestageableV1=(kind:string):boolean=>kind==="receipt-missing"||kind==="snapshot-missing"||kind==="loader-missing";
/** 🧯️ The cause of a candidate group that cannot be used: the kind the partition store names and where (the entry, and for two captures that disagree the first path). Pure.
 * @see ./🧪️tests/🟦️.ts */
export const sealedNotRunOfGroupV1=(unusable:Readonly<{kind:string;entry:string;path?:string}>):SealedNotRunV1=>({stage:"candidate-group",kind:unusable.kind,line:unusable.entry+(unusable.path===undefined?"":" | "+unusable.path)+(sealedRestageableV1(unusable.kind)?" | staging it again did not produce it (SEMIO_REPO_SEAL=promote repo <command> stages it)":"")});
/** 🧯️ The cause of a candidate door that gave no answer: its stage, the exit status or signal (else the error class) and the first error line it wrote. Pure.
 * @see ./🧪️tests/🟦️.ts */
export const sealedNotRunOfDoorV1=(detail:Readonly<{stage:"spawn"|"timeout"|"exited-before-start";exit:number|null;signal:string|null;error:string;line:string}>):SealedNotRunV1=>({stage:detail.stage,kind:detail.signal!==null?"signal "+detail.signal:detail.exit!==null?"exit "+detail.exit:detail.error!==""?detail.error.split(":")[0]!:"none",line:detail.line!==""?detail.line:detail.error!==""?detail.error:"-"});
/** 🧾️ How the verification of the candidate group ended: not required, not run (an entry was refused), or the exit status of the suites. */
export type SealedVerificationV1=Readonly<{required:boolean;ran:boolean;exitCode:number|null}>;
/** ⚖️ The reason a promotion commits or rolls back. */
export type SealedVerdictReasonV1="green"|"nothing-staged"|"blocked"|"unstable"|"lock-timeout"|"load-timeout"|"commit-lock-missing"|"stage-missing"|"moved"|"group-failed"|"commit-failed"|"tests-failed"|"tests-not-run";
/** 🧯️ The reasons a commit that began can still fail, each its own condition: the lock of an entry was not obtained at the commit, the staged candidate is gone from the store, a peer moved the pointer after the candidate was staged, the group admission failed or threw, the commit itself threw. */
export type SealedCommitFailureV1="commit-lock-missing"|"stage-missing"|"moved"|"group-failed"|"commit-failed";

/** ⚖️ Decides whether the staged entries go live: only when no entry is refused and, when verification is required, the suites ran and ended with status 0 (a promotion with nothing staged commits nothing and succeeds). Anything else rolls the whole promotion back: no pointer moves. Pure.
 * @see ./🧪️tests/🐍️.py */
export function sealedCommitVerdictV1(entries:readonly SealedStageOutcomeV1[],verification:SealedVerificationV1):Readonly<{action:"commit"|"rollback";reason:SealedVerdictReasonV1}>{
 for(const refusal of ["blocked","unstable","lock-timeout","load-timeout"] as const)if(entries.includes(refusal))return {action:"rollback",reason:refusal};
 if(verification.required){
  if(!verification.ran||verification.exitCode===null)return {action:"rollback",reason:"tests-not-run"};
  if(verification.exitCode!==0)return {action:"rollback",reason:"tests-failed"};
 }
 return {action:"commit",reason:entries.includes("staged")?"green":"nothing-staged"};
}

/** 📝️ The line a promotion appends to the promotion record of an entry: what was tested against which candidate and how it ended, so the record says what a live snapshot has passed. */
export type SealedTestedRecordV1=Readonly<{atMs:number;digest:string;verdict:"commit"|"rollback";reason:SealedVerdictReasonV1;blockedAgainst?:string;notRun?:SealedNotRunV1;tested:Readonly<{command:readonly string[];exitCode:number|null;milliseconds:number}>|null;entries:readonly Readonly<{entry:string;digest:string;outcome:SealedStageOutcomeV1;blockedLocation?:SealedBlockedLocationV1}>[]}>;

/** 🧯️ The reason a commit that did not end `promoted` names: `no-lock` is a lock that was not obtained, `unstaged` a staged candidate that is gone from the store, `moved` a peer that promoted after the staging, anything else a commit that failed. Pure.
 * @see ./🧪️tests/🐍️.py */
export const sealedCommitFailureOfV1=(status:string):SealedCommitFailureV1=>status==="no-lock"?"commit-lock-missing":status==="unstaged"?"stage-missing":status==="moved"?"moved":"commit-failed";

/** 🏷️ The key of the bilingual text of a rollback: `rolledBack` and the reason in Pascal case (`moved` is `rolledBackMoved`, `lock-timeout` is `rolledBackLockTimeout`). Pure.
 * @see ./🧪️tests/🐍️.py */
export const sealedRollbackTextKeyV1=(reason:SealedVerdictReasonV1):string=>"rolledBack"+reason.split("-").map(word=>word.charAt(0).toUpperCase()+word.slice(1)).join("");

/** 🌳️ Whether two captures hold the same files (path and content digest, whatever the order and the stamps): the tree a peer promoted is the tree that was tested. Pure.
 * @see ./🧪️tests/🐍️.py */
export const sealedTreesEqualV1=(left:readonly(readonly[path:string,sha256:string])[],right:readonly(readonly[path:string,sha256:string])[]):boolean=>{
 const key=(rows:readonly(readonly[string,string])[])=>rows.map(row=>row[0]+"\0"+row[1]).sort().join("\n");
 return left.length===right.length&&key(left)===key(right);
};

/** 🔍️ How the files a peer changed (the tree the candidate was staged against, `basedOn`, against the tree the pointer names now, `current`) relate to the tested candidate: `subsumed` paths the candidate already holds with the peer's content, `outside` paths the candidate's tree (what the door and kernels can execute, so the closure the suites ran against) does not contain at all, and `intersecting` paths the candidate holds with other content, which the suites did not see. Pure.
 * @see ./🧪️tests/🐍️.py */
export type SealedPeerChangesV1=Readonly<{subsumed:number;outside:number;intersecting:readonly string[]}>;
export const sealedPeerChangesV1=(basedOn:readonly(readonly[path:string,sha256:string])[],current:readonly(readonly[path:string,sha256:string])[],candidate:readonly(readonly[path:string,sha256:string])[]):SealedPeerChangesV1=>{
 const before=new Map(basedOn),after=new Map(current),tested=new Map(candidate),intersecting:string[]=[];let subsumed=0,outside=0;
 for(const path of new Set([...before.keys(),...after.keys()])){
  if(before.get(path)===after.get(path))continue;
  if(tested.get(path)===after.get(path))subsumed++;else if(!tested.has(path))outside++;else intersecting.push(path);
 }
 return Object.freeze({subsumed,outside,intersecting:Object.freeze(intersecting.sort())});
};

/** 🧯️ Why a candidate behind a moved pointer is refused: `intersects` when the peer changed files the tested candidate holds with other content, `unreadable` when a tree needed for the comparison is gone, `not-comparable` when the pointer names nothing. */
export type SealedMovedRefusalV1="intersects"|"unreadable"|"not-comparable";

/** 🔁️ What a commit does when the pointer no longer names the snapshot the candidate was staged against: `already` when the pointer names the candidate itself (a peer committed the same snapshot: nothing to move), `restage` when the tree the pointer names equals the tree that was tested (the candidate is linked once more behind the new pointer and committed, once), `rebase` when the peer's changes are all subsumed by the candidate or outside the tested closure (the candidate is committed behind the new pointer without running the suites again, because nothing the suites saw differs), `supersede` when the peer changed files the candidate holds with other content (or a tree needed to compare them is gone) but the candidate was captured after the snapshot the pointer names now (every file of the candidate is at least as new, and it passed its own checks: it is committed behind the new pointer), `adopt` when it was captured before it (the pointer names a newer promoted snapshot: nothing is moved and the pointer is the result, like a follower adopts its leader's), `refuse` (`moved`) only when no capture time is known. Pure.
 * @see ./🧪️tests/🐍️.py */
export const sealedMovedActionV1=(facts:Readonly<{currentDigest:string|null;stagedDigest:string;treesEqual:boolean;peer?:SealedPeerChangesV1;candidateAtMs?:number;currentAtMs?:number}>):"already"|"restage"|"rebase"|"supersede"|"adopt"|"refuse"=>{
 if(facts.currentDigest!==null&&facts.currentDigest===facts.stagedDigest)return"already";
 if(facts.currentDigest!==null&&facts.treesEqual)return"restage";
 if(facts.currentDigest!==null&&facts.peer!==undefined&&facts.peer.intersecting.length===0)return"rebase";
 if(facts.currentDigest!==null&&facts.candidateAtMs!==undefined&&facts.currentAtMs!==undefined)return facts.candidateAtMs>facts.currentAtMs?"supersede":"adopt";
 return"refuse";
};

/** 🧯️ The typed refusal of a moved pointer: `intersects` with the peer's intersecting files, `unreadable` when a tree is missing, `not-comparable` when nothing was named. Pure. */
export const sealedMovedRefusalV1=(facts:Readonly<{currentDigest:string|null;peer?:SealedPeerChangesV1}>):SealedMovedRefusalV1=>facts.currentDigest===null?"not-comparable":facts.peer===undefined?"unreadable":"intersects";
