"""🧩 Derive an exact-pinned five-owner scratch bootstrap candidate."""

from difflib import unified_diff
from hashlib import sha256
from pathlib import Path

ticket = Path(__file__).parent
base = ticket / "🗑️generated/native-policy-bootstrap-test-candidate.mjs"
raw = base.read_bytes()
if sha256(raw).hexdigest() != "cbc1684905280796958fe396a57a9366c5817bb1a59106bf04fac76cbac95689":
    raise ValueError("four-owner scratch base changed")
old = raw.decode()
new = old


def replace(before, after):
    """🎯 Change exactly one known scratch anchor."""
    global new
    if new.count(before) != 1:
        raise ValueError("scratch anchor mismatch: " + before[:90])
    new = new.replace(before, after, 1)


line = next(line for line in old.splitlines() if "import {readVerifiedNativeExpectedV1}" in line)
replace(line, 'import {readFiveOwnerToken} from "../peer-five-stage-authority.ts";')
replace('const nativePolicyOwnersV1=["roster","workerObservation","workerFleet","workerSummary"];', 'const nativePolicyOwnersV1=["roster","workerObservation","workerFleet","workerSummary","storeGate"];')
replace('const nativeReadAuthorityRecordV1=token=>readVerifiedNativeExpectedV1(token);', 'const nativeReadAuthorityRecordV1=token=>readFiveOwnerToken(token);')
replace('value.version===1&&nativePolicyShapeV1(value.policies);', 'value.version===2&&nativePolicyShapeV1(value.policies);')
replace('record.version===1&&record.binarySha256===digest', 'record.version===2&&record.binarySha256===digest')
replace('''  nativeStagePointV1("before-commit");
  mkdirSync(saved,{mode:0o700});''', '''  nativeStagePointV1("before-commit");
  if(fileShaV1(target)!==digest||nativeAuthorityTokenV1(entry,digest)!==authority||JSON.stringify(nativeExpectedRecordV1(entry,digest))!==JSON.stringify(expected))throw Error("stage changed at commit boundary");
  mkdirSync(saved,{mode:0o700});''')
output = ticket / "🗑️generated/peer-five-bootstrap-candidate.mjs"
output.write_text(new)
patch = "".join(unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True), fromfile="four-owner-scratch.mjs", tofile="five-owner-scratch.mjs"))
(ticket / "🗑️generated/peer-five-bootstrap.patch").write_text(patch)
print("base", sha256(raw).hexdigest())
print("candidate", sha256(new.encode()).hexdigest())
print("patch", sha256(patch.encode()).hexdigest())
