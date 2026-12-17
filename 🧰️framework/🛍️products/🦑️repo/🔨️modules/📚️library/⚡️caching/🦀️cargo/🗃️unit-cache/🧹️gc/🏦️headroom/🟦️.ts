import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;
/** 📐️ The authored policy of the image headroom (the floor, the estimate and the writable rules); the ledger, the lease and the admission are native.
 * @see ./🧬️schema/🔣️.json
 * @see ../../../../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🏦️headroom/🦀️.rs */
export const HEADROOM_POLICY_V1=policy;

/** 🛟️ The free bytes that are never promised away: the floor share of the image, at least the minimum. */
export function headroomFloorBytesV1(volumeBytes:number,rules:Pick<typeof policy,"floorBasisPoints"|"floorMinimumBytes">=policy):number{return Math.max(rules.floorMinimumBytes,Math.floor(volumeBytes*rules.floorBasisPoints/10000));}

/** 🏗️ The room an image must keep for admission to ever succeed: the floor that is never promised away plus the largest reservation one command may ask for (the maximum share of the image), so a command always fits once the content stays below the image minus this. */
export function headroomReserveBytesV1(volumeBytes:number,rules:Pick<typeof policy,"floorBasisPoints"|"floorMinimumBytes"|"maximumShareBasisPoints">=policy):number{return headroomFloorBytesV1(volumeBytes,rules)+Math.floor(volumeBytes*rules.maximumShareBasisPoints/10000);}


/** 🧮️ What one finished command is recorded as having written: the growth of its own lane, or the growth of the image's used bytes when that is larger, no other measured writer was admitted meanwhile and the command was short enough (`trustedImageDeltaMilliseconds`) that writers outside the ledger (cache restores, collectors, other tools) cannot have filled the image in its window; a longer command is learned by its lane alone. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️.py */
export function headroomSampleBytesV1(facts:Readonly<{laneGrownBytes:number;usedBeforeBytes:number|null;usedAfterBytes:number|null;exclusive:boolean;wallMs:number}>,rules:Pick<typeof policy,"estimate">=policy):number{
 const trusted=facts.exclusive&&facts.wallMs<=rules.estimate.trustedImageDeltaMilliseconds&&facts.usedBeforeBytes!==null&&facts.usedAfterBytes!==null;
 return Math.max(0,facts.laneGrownBytes,trusted?facts.usedAfterBytes!-facts.usedBeforeBytes!:0);
}
