# Graph Host Seal Identity

Installer planning run `20261217T000102111Z-33132-a5m2r9` asked for graph-host tag `57758d918810`, while the direct child opened the older `cc42785a2f80` endpoint. The parent derives its desired host identity from the authenticated sealed door digest. The host launcher intentionally removes client-scoped invocation, capacity, partition-pin and door variables before starting a detached service. Without an independent implementation locator, the child's trampoline selected the current store pointer, which could be a different sealed generation. Replacing an old process alone could not resolve the disagreement.

The host launcher now sends `SEMIO_HOST_SEAL` only when the parent has a partition pin and a well-formed group digest; it continues to remove the caller's pin, root, door digest, invocation and other caller authority. The child trampoline resolves that digest by `repinPartitionGroupV1`, which admits only a usable retained authenticated group and issues its own pin; it refuses a missing or invalid group instead of loading the moving pointer. The existing inherited-group check verifies the door entry and required kernel coverage, and the launcher releases its own pin in `finally`. The observed snapshot and live paths for the implementation partition database resolve to the same canonical file.

Before the fix, run `20261217T000706209Z-39307-771vnq` failed on the missing host-seal export, and run `20261217T000808991Z-40162-eri8zh` showed a moved pointer loaded instead of the retained group and an absent group incorrectly accepted. After the fix, resident host-seal tests passed 3/3 (`20261217T000850378Z-40722-ks4k2p`), retained-group/refusal tests passed 2/2 (`20261217T000857609Z-40837-6qxun1`), and the neutral JSON locator vectors passed against SQLite (`20261217T001031051Z-42193-9oeynw`). No running graph host or immutable Play source was modified. A new capture and governed retry must verify the live path under the real installer.

The macOS launchd environment filter also preserves the host-seal locator while removing the caller's partition pin, root, digests and invocation; the neutral-vector and launchd-filter tests passed 2/2 with 12 assertions in `20261217T001203854Z-43524-rm36nb`.

## Replica restoration

At 16:16–16:17 Pacific the tested trampoline hunk was removed repeatedly by a concurrent writer. After two explicit reapplications, direct live reads again showed SHA-256 `05ae3abc1b3e8568e0a8ae442519e82556683e58618ffb19ea8b2eebf07424bc` without `SEMIO_HOST_SEAL` or `repinPartitionGroupV1`; the launcher half remained SHA-256 `2b5d1d097cc19df0759a5173254f0502b92e52a0f1df480a741ec846218ffb1b`. The exact tested hunk is below; it must be combined with the launcher half before a fresh capture and verified in that capture. It adds a retained-group lookup, refuses an unavailable locator, runs with the child's own group pin, and releases that pin on every terminal path.

After the release owner acquired the exact trampoline claim (`20261217T001744588Z-48209-fjfvcc`), the tested hunk was reapplied. Live reads at 16:19 and 16:20 both reported SHA-256 `f16093124d14c97c62922c0b9063d871e8f97475c079a13246d77fede82be5fe`, with both `SEMIO_HOST_SEAL` and `repinPartitionGroupV1` present. The in-flight installer capture must still be checked independently.

Installer `20261217T001953920Z-49984-27njsn` reported completing source capture `sha256:f851e9e154b8d6e328dc21d4dc5b323b0d643669d7372bb51f9d308e37ad774c` and entered graph planning. The release owner independently verified its source lane `/Users/ueli/.l/3f08/s/repo`: trampoline `f1609312`, launcher `2b5d1d09`, and policy `15100810`.

```diff
-import{acquirePartitionGroupV1,adoptPartitionPinV1,partitionGroupDigestV1,partitionGroupV1,partitionUsableV1,readPartitionPinV1,releasePartitionPinV1}from"../🔀️partition/📌️retention/🟦️.ts";
+import{acquirePartitionGroupV1,adoptPartitionPinV1,partitionGroupDigestV1,partitionGroupV1,partitionUsableV1,readPartitionPinV1,releasePartitionPinV1,repinPartitionGroupV1}from"../🔀️partition/📌️retention/🟦️.ts";
@@
 export async function startImplementationV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv,options:TrampolineOptionsV1={}):Promise<void>{
- const code=await superviseWorkersV1({argv,environment,run:async(next,env)=>{process.exitCode=undefined;await startOnceV1(root,next,env as NodeJS.ProcessEnv,options);return typeof process.exitCode==="number"?process.exitCode:undefined;}});
- process.exitCode=code;
+ const seal=environment.SEMIO_HOST_SEAL;let held:ReturnType<typeof repinPartitionGroupV1>;
+ if(seal!==undefined){try{if(/^[a-f0-9]{64}$/u.test(seal))held=repinPartitionGroupV1(root,seal,options.policy??sealedPolicyV1);}catch{}if(!held){process.stderr.write("The requested host seal is no longer retained / Das angeforderte Host-Siegel ist nicht mehr vorhanden\n");process.exitCode=1;return;}}
+ const nextEnvironment={...environment};delete nextEnvironment.SEMIO_HOST_SEAL;
+ if(held)Object.assign(nextEnvironment,{SEMIO_SEALED_PARTITION_PIN:held.token,SEMIO_SEALED_PARTITION_ROOT:root,SEMIO_SEALED_PARTITION_DIGEST:seal,SEMIO_SEALED_DOOR_DIGEST:held.group.door.digest});
+ try{const code=await superviseWorkersV1({argv,environment:nextEnvironment,run:async(next,env)=>{process.exitCode=undefined;await startOnceV1(root,next,env as NodeJS.ProcessEnv,options);return typeof process.exitCode==="number"?process.exitCode:undefined;}});process.exitCode=code;}finally{if(held)releasePartitionPinV1(root,held.token,options.policy??sealedPolicyV1);}
 }
```
