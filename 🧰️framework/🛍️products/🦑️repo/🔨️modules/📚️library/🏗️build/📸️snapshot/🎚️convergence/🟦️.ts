import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 👁️ What one read attempt of one live file showed. */
export type SnapshotObservationV1=typeof schema.definitions.Observation.enum[number];
/** ⚖️ The verdict on one file after its bounded attempts. */
export type SnapshotOutcomeV1=typeof schema.definitions.Outcome.enum[number];
/** ⏳️ Why a capture waits. */
export type SnapshotWaitReasonV1=typeof schema.definitions.WaitReason.enum[number];
/** 📣️ A wait the capture reports: the typed reason, the seconds waited so far and the count the reason ranks (queue position, churning files, files done of `total` when the whole snapshot is taken again). */
export type SnapshotWaitV1=Readonly<{reason:SnapshotWaitReasonV1;seconds:number;count:number;total?:number;first?:string}>;

/** 🎚️ The bounded convergence rule of one file: the first complete copy whose identity did not move is stable, a missing file is absent, and once `attempts` reads are used a file that was read completely but moved is churned (the latest complete version is kept and recorded), while a file never read completely is lost (requeued). A shorter observation list than the bound leaves the verdict open (retry). The rule never waits for the file to be quiet, so it ends after `attempts` reads however fast the file changes.
 * @see ./🧪️tests/🟦️.ts */
export function snapshotConvergeV1(observations:readonly SnapshotObservationV1[],attempts:number):Readonly<{outcome:SnapshotOutcomeV1;used:number}>{
 let moved=false;
 for(const [index,observation] of observations.entries()){
  if(index>=attempts)break;
  if(observation==="stable")return {outcome:"stable",used:index+1};
  if(observation==="absent")return {outcome:"absent",used:index+1};
  if(observation==="moved")moved=true;
 }
 const used=Math.min(observations.length,attempts);
 if(used<attempts)return {outcome:"retry",used};
 return {outcome:moved?"churned":"lost",used};
}
