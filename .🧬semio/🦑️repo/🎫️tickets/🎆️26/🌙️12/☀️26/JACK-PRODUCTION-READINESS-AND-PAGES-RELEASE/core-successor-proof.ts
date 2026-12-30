import pins from "./core-successor-pins.json";

type Row=Readonly<{path:string;sha256:string|null}>;
const hex=/^[a-f0-9]{64}$/u,run=/^[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+$/u;
const keys=["version","capsuleInventorySha256","rInventorySha256","landingRun","landingState","landingExitCode","beforeSnapshotDigest","afterSnapshotDigest","rBefore","rAfter","candidateBefore","candidateAfter"];
const equalRows=(actual:unknown,expected:readonly Row[]):boolean=>{
 if(!Array.isArray(actual)||actual.length!==expected.length)return false;
 const seen=new Map<string,string|null>();
 for(const row of actual){
  if(!row||typeof row!=="object"||Object.keys(row).sort().join(",")!=="path,sha256"||typeof row.path!=="string"||(row.sha256!==null&&(typeof row.sha256!=="string"||!hex.test(row.sha256)))||seen.has(row.path))return false;
  seen.set(row.path,row.sha256);
 }
 return expected.every(row=>seen.has(row.path)&&seen.get(row.path)===row.sha256);
};

/** 🧾 Checks a projection only; callers must authenticate both held snapshots and the terminal Repo landing independently. */
export function validateCoreSuccessorV1(input:unknown):boolean{
 if(!input||typeof input!=="object"||Array.isArray(input))return false;
 const v=input as Record<string,unknown>;
 if(Object.keys(v).sort().join(",")!==[...keys].sort().join(",")||v.version!==1||v.capsuleInventorySha256!==pins.capsuleInventorySha256||v.rInventorySha256!==pins.rInventorySha256||typeof v.landingRun!=="string"||!run.test(v.landingRun)||v.landingState!=="finished"||v.landingExitCode!==0||typeof v.beforeSnapshotDigest!=="string"||!hex.test(v.beforeSnapshotDigest)||typeof v.afterSnapshotDigest!=="string"||!hex.test(v.afterSnapshotDigest))return false;
 const candidateBefore=pins.candidate.map(row=>({path:row.path,sha256:row.base})),candidateAfter=pins.candidate.map(row=>({path:row.path,sha256:row.after}));
 const after=new Map(candidateAfter.map(row=>[row.path,row.sha256]));
 const rAfter=pins.r.map(row=>({path:row.path,sha256:after.get(row.path)??row.sha256}));
 return equalRows(v.rBefore,pins.r)&&equalRows(v.rAfter,rAfter)&&equalRows(v.candidateBefore,candidateBefore)&&equalRows(v.candidateAfter,candidateAfter);
}
