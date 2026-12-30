from pathlib import Path
import base64, difflib, hashlib, json, subprocess

ticket = Path(__file__).parent
root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed")
paths = [root / name for name in ("📤️promotion/🟦️.ts", "🔁️promoter/🟦️.ts", "🚦️trampoline/🟦️.ts")]
request = json.dumps({"paths": [str(path) for path in paths]}, ensure_ascii=False)
command = ["repo", "fleet", "mesh", "call", "g1-server", "read", "--json", "--input=" + request]
reply = subprocess.run(command, capture_output=True, check=True, text=True, timeout=60)
remote_rows = {row["path"]: row for row in json.loads(reply.stdout)["result"]["rows"]}
remote = {}
local = {}
for path in paths:
    row = remote_rows[str(path)]
    data = base64.b64decode(row["base64"])
    if hashlib.sha256(data).hexdigest() != row["sha256"]:
        raise ValueError("peer digest mismatch: " + str(path))
    remote[path] = data.decode()
    local[path] = path.read_text()

def replace_one(text, before, after):
    count = text.count(before)
    if count != 1:
        raise ValueError("expected one occurrence, got " + str(count) + ": " + before[:140])
    return text.replace(before, after, 1)

def line_starting(text, start):
    rows = [line for line in text.splitlines() if line.startswith(start)]
    if len(rows) != 1:
        raise ValueError("expected one line for " + start + ", got " + str(len(rows)))
    return rows[0]

promotion, promoter, trampoline = paths
m = local[promotion]
m = replace_one(m, "sealedTreeDriftV1,sealedTreeOfCaptureV1", "sealedTreeDriftV1,sealedExactSourceV1,sealedTreeOfCaptureV1")
m = replace_one(m, line_starting(m, " const exactSince="), " const exactSince=(value:{receipt:SealedReceiptV1|undefined}|undefined)=>!strict||sealedExactSourceV1(workspace,value?.receipt,policy,environment,dependencies.commandStartedMs);")
if "const promotionCapacityV1:unique symbol" not in m:
    m = replace_one(m, "const promotionRetryV1:unique symbol=Symbol(\"promotion-retry\");", "const promotionRetryV1:unique symbol=Symbol(\"promotion-retry\");\nconst promotionCapacityV1:unique symbol=Symbol(\"promotion-capacity\");")
m = replace_one(m, "readonly current?:boolean;", "readonly current?:boolean;\n readonly waitForLeader?:boolean;")
if "Called under the lock of the entry once a promotion is really due" in m:
    m = replace_one(m, "Called under the lock of the entry once a promotion is really due", "Called outside the lock after checking that a promotion is really due")
m = replace_one(m, "demanding=dependencies.current===true||dependencies.stage===true,bound=", "demanding=dependencies.current===true||dependencies.stage===true||dependencies.waitForLeader===true,bound=")
if "let capacityGranted=dependencies.due===undefined" not in m:
    m = replace_one(m, "const outcome=await withPromotionLockV1<SealedResolutionV1>(entry,", "let capacityGranted=dependencies.due===undefined,outcome:SealedResolutionV1|undefined;\n for(;;){\n const attempt=await withPromotionLockV1<SealedResolutionV1|typeof promotionCapacityV1>(entry,")
    m = replace_one(m, "Promise<SealedResolutionV1|typeof promotionRetryV1>", "Promise<SealedResolutionV1|typeof promotionRetryV1|typeof promotionCapacityV1>")
    m = replace_one(m, 'const started=now();say("promoting"', 'if(!capacityGranted)return promotionCapacityV1;\n  const started=now();say("promoting"')
    m = replace_one(m, "await dependencies.due?.();signal.throwIfAborted();", "signal.throwIfAborted();")
    m = replace_one(m, 'await step("unlock");\n if(outcome)return outcome;', 'await step("unlock");\n if(attempt===promotionCapacityV1){await dependencies.due!();signal.throwIfAborted();capacityGranted=true;continue;}\n outcome=attempt;break;\n }\n if(outcome)return outcome;')
held = line_starting(remote[promotion], "   if(dependencies.current===true&&((candidate.held?")
m = replace_one(m, "   signal.throwIfAborted();\n   captures++;", held.replace("dependencies.current===true", "strict") + "\n   signal.throwIfAborted();\n   captures++;")
local_tree_guard = line_starting(m, "  if(strict&&((candidate.held?")
server_tree_guard = line_starting(remote[promotion], "  if(dependencies.current===true&&tree===null)")
m = replace_one(m, local_tree_guard, server_tree_guard.replace("dependencies.current===true", "strict"))
m = replace_one(m, "    let provenFiles:SealedCandidateV1", "    if(strict)return block(refused,tree,true);\n    let provenFiles:SealedCandidateV1")
local_final_guard = line_starting(m, "  if(strict&&tree!==null&&!sealedTreeDriftV1")
server_final_guard = line_starting(remote[promotion], "  if(dependencies.current===true&&(!tree||!sealedTreeDriftV1")
m = replace_one(m, local_final_guard, server_final_guard.replace("dependencies.current===true", "strict"))
local_receipt = line_starting(m, "  const previousReceipt=current?.receipt,changes=")
server_receipt = line_starting(remote[promotion], "  const previousReceipt=current?.receipt,changes=")
server_witness = line_starting(remote[promotion], "  const {exactSource:priorWitness")
m = replace_one(m, local_receipt, server_receipt + "\n" + server_witness.replace("dependencies.current===true", "strict"))

p = remote[promoter]
if p != local[promoter]:
    raise ValueError("promoter differs between peer and local; reconcile first")
p = replace_one(p, "current?:boolean;commandStartedMs?:number", "current?:boolean;waitForLeader?:boolean;commandStartedMs?:number")
p = replace_one(p, "...(options.current?{current:true}:{}),", "...(options.current?{current:true}:{}),...(options.waitForLeader?{waitForLeader:true}:{}),")

tr = remote[trampoline]
tr = replace_one(tr, line_starting(tr, "function startVerdictV1("), line_starting(local[trampoline], "function startVerdictV1("))
tr = replace_one(tr, line_starting(tr, " if(current)return{action:sealedExactSourceV1"), line_starting(local[trampoline], " if(current)return{action:sealedExactSourceV1"))
for variable in ("verdict", "kernelVerdict"):
    prefix = " const " + variable + "=" if variable == "verdict" else "  const " + variable + "="
    tr = replace_one(tr, line_starting(tr, prefix), line_starting(local[trampoline], prefix))
tr = replace_one(tr, "readonly current?:true;readonly signal", "readonly current?:true;readonly waitForLeader?:true;readonly signal")
tr = replace_one(tr, "...demand?.current===true?{current:true}:{},", "...demand?.current===true?{current:true}:{},...demand?.waitForLeader===true?{waitForLeader:true}:{},")
tr = replace_one(tr, "...currentCommand?{current:true as const}:{},...due?{due}:{}", "...currentCommand?{current:true as const}:{},...stageCommand?{waitForLeader:true as const}:{},...due?{due}:{}")

m = replace_one(m, "sealedExactSourceV1(workspace,value?.receipt,policy,environment,dependencies.commandStartedMs)", "sealedExactSourceV1(workspace,value?.receipt,policy,environment)")
m = replace_one(m, "served,demanding,since:now(),waiting:", "served,demanding,since:commandStartedMs,waiting:")
tr = replace_one(tr, "sealedExactSourceV1(root,readSealedReceiptV1(store,pointer.digest),policy,environment,startedAtMs)", "sealedExactSourceV1(root,readSealedReceiptV1(store,pointer.digest),policy,environment)")

merged = {promotion:m, promoter:p, trampoline:tr}
for name, originals in (("server", remote), ("local", local)):
    out = []
    for path in paths:
        out.extend(difflib.unified_diff(originals[path].splitlines(True), merged[path].splitlines(True), fromfile=str(path), tofile=str(path), n=2))
    (ticket / "🗑️generated" / ("refreshed-promotion-current-api-from-" + name + ".patch")).write_text("".join(out))
lines = ["# Promotion Reconciliation Proposal", "", "Read-only in-memory merge of freshly read server and local versions. The patches are proposals only; they have not been applied or behavior-tested. Server and local source may move immediately after this comparison.", ""]
for path in paths:
    lines.append("- `" + str(path) + "`: server `" + hashlib.sha256(remote[path].encode()).hexdigest() + "`, local `" + hashlib.sha256(local[path].encode()).hexdigest() + "`.")
lines += ["", "The candidate keeps the server retry loop, localized exact-source refusals, lease release and receipt preservation; the local watchdog wait, staged strictness and command-start checks; and the proposed two-phase capacity wait and readiness wait demand. It requires review and red-to-green tests including exact-source, retry, cancellation, staged leases and peer publication before use.", ""]
(ticket / "promotion-reconciliation-refresh.md").write_text("\n".join(lines))
print("Generated two unapplied proposals from validated peer bytes.", flush=True)
import sys
if "--check" in sys.argv:
    result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "check-proposal-syntax.ts")], input=json.dumps({str(path): merged[path] for path in paths}), capture_output=True, text=True, timeout=90)
    print(result.stdout, end="", flush=True)
    if result.returncode:
        raise RuntimeError("proposal syntax parse failed: " + result.stderr[-2000:])
    with (ticket / "promotion-reconciliation-refresh.md").open("a") as report:
        report.write("\nThe three in-memory candidate TypeScript modules parsed with the existing Babel parser. This verifies syntax only, not type correctness or behavior.\n")

