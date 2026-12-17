"""🗜 Independent oracle of the one memory model: the backing-store pressure is the compressed memory plus the swap in use, and admission with `pressureCharge.backingBasisPoints` takes back the credited compressed pages beyond the allowed share plus the backing above that share of the physical memory, never more than the available memory and never more than `maximumBasisPoints` of the physical memory. Prints one row per case with the backing, the excess and the megabytes admission takes. The warden-side fact (a case the memory warden reads at depth 1 or more has an excess) is asserted by the TypeScript test.
@see ./🔣️.json"""
import json,os,sys
here=os.path.dirname(os.path.abspath(__file__))
policy=json.load(open(os.path.join(here,"../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"),encoding="utf-8"))["hostCapacity"]
vectors=json.load(open(os.path.join(here,"🔣️.json"),encoding="utf-8"))
memory=policy["memory"];rules=memory["pressureCharge"]
guard=json.load(open(os.path.join(here,"../../🛡️warden/🧬️schema/🔣️.json"),encoding="utf-8"))["definitions"]["Policy"]["const"]["swapUsedGuardBasisPoints"]
total=vectors["total"];rows=[]
for case in vectors["cases"]:
    compressed=case["compressed"];backing=compressed+case["swap"]
    allowed=total*guard//10000;excess=max(0,backing-allowed)
    credited=compressed*memory["compressedReclaimBasisPoints"]//10000
    kept=compressed*(10000-rules["compressedBasisPoints"])//10000
    ceiling=total*rules["maximumBasisPoints"]//10000
    taken=min(vectors["available"],max(0,credited-kept)+excess,ceiling)
    rows.append({"name":case["name"],"compressed":compressed,"swap":case["swap"],"backing":backing,"share":guard,"excess":excess,"taken":taken})
json.dump(rows,sys.stdout)
