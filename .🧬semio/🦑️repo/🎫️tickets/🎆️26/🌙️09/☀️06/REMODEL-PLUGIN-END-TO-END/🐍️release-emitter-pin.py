"""🔒 Ports the reviewed snapshot-emitter handoff to the pinned release builder."""

from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path


def segment(text, first, last):
    start = text.index(first)
    return text[start:text.index(last, start)]


def replace_once(text, previous, current):
    if current in text:
        return text
    if text.count(previous) != 1:
        raise ValueError(f"Pinned source changed around {previous.splitlines()[0]}")
    return text.replace(previous, current, 1)


def replay_segment(pinned, live, first, last, expected):
    previous = segment(pinned, first, last)
    current = segment(live, first, last)
    if current != previous and sha256(previous.encode()).hexdigest() != expected:
        raise ValueError(f"Unreviewed pinned segment at {first}")
    return replace_once(pinned, previous, current)


parser = ArgumentParser(description=__doc__)
parser.add_argument("live", type=Path)
parser.add_argument("pinned", type=Path)
parser.add_argument("--apply", action="store_true")
args = parser.parse_args()
live, pinned = args.live.resolve(), args.pinned.resolve()
if live == pinned:
    raise ValueError("Pinned production build must be separate from the shared checkout")

plugin = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
driver = plugin / "🏗️build/🧩️driver-stages/🟦️.ts"
helper = driver.with_name("snapshot-emitter.ts")
contract = driver.parent / "📋️contract/🟦️.ts"
handoff = plugin / "🖨️describe/🛠️emitter/🤝️release-handoff/🟦️.ts"
live_driver = (live / driver).read_text(encoding="utf-8")
pinned_driver = (pinned / driver).read_text(encoding="utf-8")
if "const checkSnapshotRelease=" not in live_driver or "snapshot-prerequisite" not in live_driver:
    raise ValueError("Reviewed snapshot handoff is missing")

anchor = 'import {withPreparedPlaygroundProductsV1}'
patched_driver = replace_once(pinned_driver, anchor, 'import {prepareSnapshotEmitterV1} from "./snapshot-emitter.ts";\n' + anchor)
patched_driver = replay_segment(patched_driver, live_driver, "const run = (root: string, snapshotDigest?: string", 'if (mode !== "release" && !options.snapshotSources', "ceffb381091fe10f707915972a82a69c934c651553f59d032b30835b9b059caa")
patched_driver = replay_segment(patched_driver, live_driver, "const buildsEmitter=", "const withBrowserLeaseTask:", "a6daae74bfc4511b64e18493613fb18e5c715dc1fe9744e56797f89266ba17d5")
patched_driver = replace_once(patched_driver, "releaseEmitter?:DescriptorEmitterReleaseJobV1; independentJobs", "releaseEmitter?:DescriptorEmitterReleaseJobV1;snapshotRelease?:true; independentJobs")
snapshot_run = segment(live_driver, "  const snapshotRun=async()=>{", "  try{\n   if(requested!==undefined&&options.sourceProof===undefined")
retained_run = segment(live_driver, "  try{\n   if(requested!==undefined&&options.sourceProof===undefined", "  catch(error){").rstrip("\n")
patched_driver = replace_once(patched_driver, "  try{return await run(root,proof.digest);}", snapshot_run + retained_run)
registry_import = next(line for line in live_driver.splitlines() if line.startswith("import {withManagedCheckoutCargoRegistrySourceV1}"))
if registry_import not in patched_driver:
    patched_driver = registry_import + "\n" + patched_driver
retained_prepare = next(line for line in live_driver.splitlines() if 'typeof snapshotSources === "string"' in line and "prepare:" in line)
patched_driver = replace_once(patched_driver, "    prepare:()=>prepareComponentOwnersV1(repoRoot,plan,invocation,environment,control),", retained_prepare)

original_handoff = (pinned / handoff).read_text(encoding="utf-8")
handoff_anchor = "   issued.add(request);\n   return Object.freeze({\n"
patched_handoff = replace_once(original_handoff, handoff_anchor, handoff_anchor + "    request,\n")
if patched_handoff != (live / handoff).read_text(encoding="utf-8"):
    raise ValueError("Unreviewed release-handoff changes")

helper_text = (live / helper).read_text(encoding="utf-8")
if (pinned / helper).exists() and (pinned / helper).read_text(encoding="utf-8") != helper_text:
    raise ValueError("Pinned snapshot-emitter helper differs")
contract_text = (live / contract).read_text(encoding="utf-8")
pinned_contract_digest = sha256((pinned / contract).read_bytes()).hexdigest()
if pinned_contract_digest not in {
    "b585e809592fdda164b70e917ebb251f7e8ee0e6e50ed66b02af7d8a8e5d7d1c",
    "5f93ad392b28330f7319de08622561444a358e6ed908f1bd0cf5cbd0c24bfaf1",
}:
    raise ValueError("Pinned component describe contract differs")
reviewed = (
    (contract, contract_text, "5f93ad392b28330f7319de08622561444a358e6ed908f1bd0cf5cbd0c24bfaf1"),
    (helper, helper_text, "fc9dc7c51604988763ea6f92344b6366120363f82aa18a6bfcb89d0beb754b55"),
    (handoff, patched_handoff, "bd2d6cd4961479608ccb64fb811e8f67e9cf7ed029a7d472b2998b09fac69bac"),
    (driver, patched_driver, "e50a1cd17428f8a967c1042d7009635cbf1bef90c662eca8b8898a7fddeee459"),
)
for path, text, digest in reviewed:
    if sha256(text.encode()).hexdigest() != digest:
        raise ValueError(f"Pinned output differs from the reviewed source: {path}")
for path, text, _ in reviewed:
    destination = pinned / path
    if not destination.exists() or destination.read_text(encoding="utf-8") != text:
        if args.apply:
            destination.write_text(text, encoding="utf-8")
        print(path)
