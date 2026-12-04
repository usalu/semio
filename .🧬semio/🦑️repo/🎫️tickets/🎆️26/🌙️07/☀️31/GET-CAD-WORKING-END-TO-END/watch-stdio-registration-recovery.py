"""⏳ Admit one native Stdio registration retry after the held decode compile failure."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import time

from watch_priority_owners import alive, positive_pid

HERE=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("stdio_native",HERE/"watch-stdio-cad-descriptor.py")
native=importlib.util.module_from_spec(spec)
spec.loader.exec_module(native)
FAILURE_SOURCE=Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🦀️.rs")

def admitted(owner_exited, terminals, decode_error, source_changed):
    """🛂 Require the one failed Cargo terminal after exact owner retirement."""
    return owner_exited and len(terminals)==1 and terminals[0]>0 and decode_error and source_changed

def lifetime_error(lines):
    """🔎 Bind E0261 to the retained native decoder rather than other Rust crates."""
    for index,line in enumerate(lines):
        if line.startswith("error[E0261]: use of undeclared lifetime name") and "'decode" in line:
            path=" ".join(lines[index+1:index+5]).replace(chr(92),"/")
            if "semio-framework-value-native-decoding-" in path and "🛬️decode/" in path and "♻️retirement/🦀️.rs:" in path:
                return True
    return False

def predecessor_proof(label, owner, wrapper, corrected):
    """🔐 Join the old owner, outer command, source observation and repaired live bytes."""
    output=native.GENERATED/f"stdio-cad-current-native-proof-{label}"
    watch=native.GENERATED/f"stdio-cad-current-native-watch-{label}.log"
    log=output/"registration.log"
    observed=output/"registration-source-observed.json"
    failure=output/"registration-decode-failure-source.json"
    for path in (watch,log,observed,failure):
        if path.is_symlink() or not path.is_file():raise ValueError("Missing or nonregular predecessor evidence")
    record=json.loads(failure.read_bytes())
    original=json.loads(observed.read_bytes())
    if record.get("snapshot")!=original.get("snapshot") or record.get("observationSha256")!=native.digest(observed):
        raise ValueError("Failure source is not tied to the observed registration snapshot")
    old_sha=record.get("failedSourceSha256","")
    live_sha=native.digest(native.ROOT/FAILURE_SOURCE)
    lines=log.read_text(encoding="utf-8",errors="replace").splitlines()
    terminals=[int(match[1]) for line in lines if (match:=re.fullmatch(r"Cargo proof exit (-?[0-9]+)",line))]
    driver=watch.read_text(encoding="utf-8",errors="replace").splitlines()
    header=re.fullmatch(r"Deferred Stdio CAD proof owner PID ([1-9][0-9]*); waiting on .+",driver[0] if driver else "")
    if header is None or int(header[1])!=owner:
        raise ValueError("Registration predecessor PID does not match the recorded owner")
    command=json.loads(lines[0].removeprefix("Command: ")) if lines and lines[0].startswith("Command: ") else []
    if command!=native.native_cargo()+["-p","semio-hub-stdio-cad","--test","registered_surfaces"]:
        raise ValueError("Registration predecessor command is not the selected native integration suite")
    if len(terminals)!=1 or driver.count(f"Registration suite exit {terminals[0]}; exact three laws not established")!=1:
        raise ValueError("Registration predecessor has no matching outer failure terminal")
    changed=bool(re.fullmatch(r"[a-f0-9]{64}",old_sha)) and old_sha!=live_sha and live_sha==corrected
    if not admitted(not any(alive(pid) for pid in (owner,wrapper)),terminals,lifetime_error(lines),changed):
        raise ValueError("Expected decode failure, corrected input or predecessor retirement was not established")
    return {"version":1,"predecessor":label,"snapshot":record["snapshot"],"failedSourceSha256":old_sha,"correctedSourceSha256":live_sha,"predecessorLogSha256":native.digest(log),"predecessorExit":terminals[0]}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--predecessor",required=True)
    parser.add_argument("--label",required=True)
    parser.add_argument("--prior-owner-pid",required=True,type=positive_pid)
    parser.add_argument("--prior-wrapper-pid",required=True,type=positive_pid)
    parser.add_argument("--corrected-sha",required=True)
    args=parser.parse_args()
    bounded=r"[a-z0-9]+(?:-[a-z0-9]+)*"
    if any(len(label)>32 or not re.fullmatch(bounded,label) for label in (args.predecessor,args.label)) or args.predecessor==args.label:
        parser.error("Distinct bounded labels required")
    if args.prior_owner_pid==args.prior_wrapper_pid or not re.fullmatch(r"[a-f0-9]{64}",args.corrected_sha):
        parser.error("Distinct process identities and exact corrected source SHA-256 required")
    log=native.GENERATED/f"stdio-cad-registration-recovery-{args.label}.log"
    pids=(args.prior_owner_pid,args.prior_wrapper_pid)
    with log.open("x",encoding="utf-8",buffering=1) as stream:
        print(f"Registration recovery owner PID {os.getpid()}; awaiting {list(pids)}",file=stream)
        deadline=time.monotonic()+native.WAIT_SECONDS
        while any(alive(pid) for pid in pids):
            if time.monotonic()>=deadline:
                print("Registration predecessor did not retire",file=stream)
                return 124
            time.sleep(10)
        try:
            proof=predecessor_proof(args.predecessor,*pids,args.corrected_sha)
            claim=native.GENERATED/f"stdio-cad-registration-recovery-{args.predecessor}.claim.json"
            with claim.open("x",encoding="utf-8") as file:
                json.dump({"label":args.label,**proof},file,indent=2)
                file.flush()
                os.fsync(file.fileno())
            if predecessor_proof(args.predecessor,*pids,args.corrected_sha)!=proof:
                raise ValueError("Predecessor evidence changed after recovery claim")
        except (OSError,ValueError,TypeError,KeyError) as error:
            print(f"Registration recovery refused: {error}",file=stream)
            return 2
        output=native.GENERATED/f"stdio-cad-current-native-proof-{args.label}"
        output.mkdir(exist_ok=False)
        print("Verified failed owner and corrected source; starting registration only",file=stream)
        code=native.run_registration(native.native_cargo(),{**os.environ,"SEMIO_LANGUAGE":"en"},output)
        print(f"Registration recovery exit {code}",file=stream)
        return code

if __name__=="__main__":
    raise SystemExit(main())
