/** 📋️ Bounds the exact array differences already computed by membership publication. */
export function cargoMembershipDriftV1(authored:readonly string[],expected:readonly string[],authoredExclude:readonly string[],expectedExclude:readonly string[]){
 const a=new Set(authored),e=new Set(expected),ae=new Set(authoredExclude),ee=new Set(expectedExclude),groups=[expected.filter(x=>!a.has(x)),authored.filter(x=>!e.has(x)),expectedExclude.filter(x=>!ae.has(x)),authoredExclude.filter(x=>!ee.has(x)),authored.filter(x=>ae.has(x))].map(rows=>[...new Set(rows)].sort());let remaining=16,omitted=0;const bounded=groups.map(rows=>{const keep=rows.slice(0,remaining);remaining-=keep.length;omitted+=rows.length-keep.length;return keep.map(value=>value.slice(0,160));});return Object.freeze({missing:bounded[0]!,extra:bounded[1]!,excludeMissing:bounded[2]!,excludeExtra:bounded[3]!,excludedMembers:bounded[4]!,omitted});
}

/** 🚨️ Carries bounded drift without changing the existing refusal message. */
export class CargoMembershipStaleV1 extends Error{
 readonly detail:ReturnType<typeof cargoMembershipDriftV1>;
 constructor(manifest:string,detail:ReturnType<typeof cargoMembershipDriftV1>){super(`Cargo source membership is stale: ${manifest}`);this.detail=detail;}
}
