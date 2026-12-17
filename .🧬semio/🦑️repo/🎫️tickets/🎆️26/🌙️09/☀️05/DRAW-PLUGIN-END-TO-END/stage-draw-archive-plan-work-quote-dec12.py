"""📐 Verify Draw archive packet Work preflight against the real authoring wallet."""
import difflib
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent
live = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗺️archive-plan.rs")
raw = live.read_bytes()
assert hashlib.sha256(raw).hexdigest() == "06f18e4c5e6148bb507a3a58127e09c9740da9e480b4623b4617f33a23d81b32"
before = raw.decode()
marker = "\nimpl PlanBytes{"
assert before.count(marker) == 1
assert before.count("||!effect.performed(256)?") == 3
assert before.count("||!effect.performed(self.len as u64)?") == 1
after = before.replace(marker, "\nconst PLAN_PACKET_BUILD_WORK: u64 = 256;\n" + marker)
after = after.replace("||!effect.performed(256)?", "||effect.remaining_work_units()?<PLAN_PACKET_BUILD_WORK||!effect.performed(PLAN_PACKET_BUILD_WORK)?")
after = after.replace("||!effect.performed(self.len as u64)?", "||effect.remaining_work_units()?<self.len as u64||!effect.performed(self.len as u64)?")

if sys.argv[1] == "stage":
    patch = difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=f"a/{live}", tofile=f"b/{live}")
    (ticket/"draw-archive-plan-work-quote-dec12.DRAFT.patch").open("x").writelines(patch)
    print(hashlib.sha256(after.encode()).hexdigest())
    sys.exit(0)

assert sys.argv[1] in ("baseline","candidate")
scratch = ticket/"🗑️generated/apq"
scratch.mkdir(exist_ok=True)
root = Path.cwd()/".cache/b/r/m/u/l/p43afb/debug/build"
rsp = (ticket/"🗑️generated/draw-worker-real.rsp").read_text().splitlines()
known = {v.split("=", 1)[0]:Path(v.split("=", 1)[1]) for v in rsp if "=" in v and v.startswith("semio_")}
framework = known["semio_framework_value"].with_suffix(".rlib")
assert framework.is_file()
metadata = subprocess.run(["repo","tools","exec","--light","rustc","--","-Zls=all",str(framework.with_suffix(".rmeta"))], check=True, capture_output=True, text=True).stdout
contract = [path for path in (root/"semio-framework-value-control-contract").glob("*/out/*.rlib") if path.stem.removeprefix("lib") + " hash " in metadata]
assert len(contract) == 1, contract
search = [token for i,v in enumerate(rsp[:-1]) if v == "-L" for token in ("-L", rsp[i+1])]
arguments = scratch/"args.rsp"
arguments.write_text("\n".join(search)+"\n")
binary = scratch/sys.argv[1]
test = (ticket/"draw-archive-plan-work-quote-dec12.rs").read_text()
subprocess.run(
    ["repo","tools","exec","--light","rustc","--","--edition=2024","--crate-name","draw_archive_plan_quote","--test",
     "-o",str(binary),"--extern",f"semio_framework_value={framework}","--extern",
     f"semio_framework_value_control_contract={contract[0]}","--extern",f"semio_framework_value={framework.with_suffix('.rmeta')}","--extern",f"semio_framework_value_control_contract={contract[0].with_suffix('.rmeta')}","@"+str(arguments),"-"],
    input=(before if sys.argv[1] == "baseline" else after) + "\n" + test,
    text=True, check=True,
)
result = subprocess.run([str(binary),"--nocapture","--test-threads=1"], text=True, capture_output=True, timeout=30)
print(result.stdout, end="")
print(result.stderr, end="", file=sys.stderr)
result.check_returncode()
fixture = json.loads((ticket/"draw-archive-plan-work-quote-dec12.json").read_text())
packets = [json.loads(line.split("archive-packet ",1)[1].split(" ",1)[1]) for line in result.stdout.splitlines() if "archive-packet " in line]
assert packets == fixture["packets"]
print(f"Verified {len(packets)} canonical archive packets with Python json.")
