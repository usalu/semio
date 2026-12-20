import { withForegroundPromotionAdmissionV1 } from "../../🎫️admission/🟦️.ts";
import { repinPartitionGroupV1 } from "../../../🔀️partition/📌️retention/🟦️.ts";
import { sealedPolicyV1 } from "../../../🟦️.ts";

const [root, digest, keepPrevious] = process.argv.slice(2);
if (!root || !digest || !keepPrevious) throw Error("Missing worker fixture input");
const policy = { ...sealedPolicyV1, quietMilliseconds: 0, keepPrevious: Number(keepPrevious) };
const signal = AbortSignal.timeout(3000);
const owned = await withForegroundPromotionAdmissionV1(root, ["door", "kernel"], {
  policy, signal, since: Date.now(), demanding: true, waiting: () => {},
}, () => undefined, async () => repinPartitionGroupV1(root, digest, policy));
if (!owned) throw Error("Fixture publication missing");
process.stdout.write(JSON.stringify({ root, digest, owner: process.pid, token: owned.token }) + "\n");
process.stdin.resume();
await new Promise<void>(resolve => process.stdin.once("end", resolve));
