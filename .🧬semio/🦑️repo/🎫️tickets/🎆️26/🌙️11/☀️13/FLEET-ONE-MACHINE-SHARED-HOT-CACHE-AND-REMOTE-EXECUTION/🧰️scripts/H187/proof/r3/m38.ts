import policy from"./m30.json"with{type:"json"};

type Declared=(typeof policy.partitions)[keyof typeof policy.partitions];
/** 📏️ One partition as resolved for a capacity: its authored fields (without the slack) plus the `capacityBytes` the image has or is born with and the logical limit that leaves the filesystem its slack. */
export type ResolvedRepositoryPartitionV1=Readonly<Record<string,unknown>&{directory:string;capacityBytes:number;maximumLogicalBytes:number}>;

/** 📏️ Resolves an authored partition for a capacity: the logical observation limit is the capacity less the declared slack, the artifact charge never exceeds what the filesystem keeps after its overhead. No capacity is declared anywhere: it comes from a receipt (an image that exists), from the host cache budget (`hostBudgetBirthBytesV1`, an image to be born) or, for a basis that must not depend on a host, from the floor below. */
export function resolveRepositoryPartitionV1(declared:Declared,capacityBytes:number):ResolvedRepositoryPartitionV1{
 const{logicalSlackBytes,...rest}=declared as Declared&{logicalSlackBytes:number},artifact=(declared as{maximumArtifactBytes?:number}).maximumArtifactBytes;
 return{...rest,capacityBytes,maximumLogicalBytes:capacityBytes-logicalSlackBytes,...artifact===undefined?{}:{maximumArtifactBytes:Math.min(artifact,capacityBytes-1048576)}};
}

/** 🧱️ The needed capacity of each partition, the basis that does not depend on any host: the larger of the floor (the smallest image that still works) and the need of its elastic rule, or else the largest need any platform declares for it. Ledger budgets, the laws that compare a share with a partition and the bound of the Bazel disk cache are computed against it; it is never what an image gets (that is the host cache budget). */
export function repositoryPartitionNeedsV1():Readonly<Record<keyof typeof policy.partitions,ResolvedRepositoryPartitionV1>>{
 const elastic=policy.elastic as Readonly<Record<string,{floorBytes:number;needBytes:number}>>;
 return Object.freeze(Object.fromEntries((Object.entries(policy.partitions) as [string,Declared][]).map(([id,declared])=>{
  const needs=Object.values((declared as{needBytes?:Readonly<Record<string,number>>}).needBytes??{}),floor=elastic[id]===undefined?Math.max(0,...needs):Math.max(elastic[id]!.floorBytes,elastic[id]!.needBytes);
  return[id,Object.freeze(resolveRepositoryPartitionV1(declared,floor))];
 }))) as Readonly<Record<keyof typeof policy.partitions,ResolvedRepositoryPartitionV1>>;
}
