import type { EditWitnessV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🟦️.ts";
export type IfcEditionV1="2x3"|"4"|"4x3";
export type ProbeStatusV1="present-unverified"|"missing"|"mismatch"|"unavailable"|"pending"|"finished-unverified"|"unbound";
export type ReadinessFactsV1=Readonly<{stdioHead:ProbeStatusV1;bimHead:ProbeStatusV1;stdioChannel:ProbeStatusV1;bimChannel:ProbeStatusV1;stdioPair:ProbeStatusV1;bimPair:ProbeStatusV1;run:ProbeStatusV1;grant:ProbeStatusV1}>;
export type CandidateReadinessV1=Readonly<{schema:"semio.test.ifc-two-human-readiness/v1";edition:IfcEditionV1;ready:false;checks:readonly Readonly<{id:string;status:ProbeStatusV1}>[];reasons:readonly string[]}>;

/** 🚦 Lists observed data separately from the owner attestations still required. */
export function candidateReadinessV1(edition:IfcEditionV1,facts:ReadinessFactsV1):CandidateReadinessV1 {
 if(!["2x3","4","4x3"].includes(edition))throw Error("ifc-readiness.edition");
 const checks=[{id:"stdio-model",status:facts.stdioHead},{id:"stdio-bim-model",status:facts.bimHead},{id:"stdio-channel",status:facts.stdioChannel},{id:"stdio-bim-channel",status:facts.bimChannel},{id:"stdio-descriptor-pair",status:facts.stdioPair},{id:"stdio-bim-descriptor-pair",status:facts.bimPair},{id:"roundtrip-run",status:facts.run},{id:"compiler-grant",status:facts.grant},{id:"component-owner",status:"unbound" as const},{id:"actor-a-session",status:"unbound" as const},{id:"actor-b-session",status:"unbound" as const},{id:"mounted-target",status:"unbound" as const},{id:"checkpoint-owner",status:"unbound" as const}];
 const reasons:string[]=[];
 for(const [id,status] of [["stdio-model",facts.stdioHead],["stdio-bim-model",facts.bimHead],["stdio-channel",facts.stdioChannel],["stdio-bim-channel",facts.bimChannel],["stdio-descriptor-pair",facts.stdioPair],["stdio-bim-descriptor-pair",facts.bimPair],["roundtrip-run",facts.run],["compiler-grant",facts.grant]] as const) reasons.push(id+"-"+status);
 reasons.push("component-attestation-unbound","actor-a-session-unbound","actor-b-session-unbound","mounted-target-unbound","checkpoint-owner-unbound");
 return {schema:"semio.test.ifc-two-human-readiness/v1",edition,ready:false,checks,reasons};
}

/** 🛑 Blocks the candidate witness until a real owner-backed readiness bridge exists. */
export function guardIfcWitnessV1(witness:EditWitnessV1,report:CandidateReadinessV1):EditWitnessV1 {
 return {id:witness.id,async observe(_stage,context){context.signal?.throwIfAborted();throw Error("ifc-readiness: "+[...new Set([...report.reasons,"runtime-authority-bridge-unbound"])].join(", "));}};
}
