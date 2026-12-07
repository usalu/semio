from pathlib import Path
import json,os,re,subprocess,sys

def routing(selection):
    command=["repo","./📜️script.ts","dev","playground","sourcing","react","prototype"]
    if not selection:
        return command, {}
    if len(selection) != 1:
        raise ValueError("One Sourcing launch selection required")
    option=selection[0]
    if option.startswith("--source-cut"):
        match=re.fullmatch(r"--source-cut=([a-f0-9]{64})",option)
        if not match:
            raise ValueError("Exact retained source digest required")
        return [*command,option], {"sourceCutDigest":match[1]}
    return [*command,"--published-emitter",option], {}

def main(args):
    prefix=Path(args[0])
    command, evidence=routing(args[1:])
    environment=dict(os.environ,SEMIO_BUILD_MODE="prototype")
    if not evidence:
        environment["SEMIO_OFFLOAD"]="never"
    with prefix.with_suffix(".launch.json").open("x") as receipt:
        child=subprocess.Popen(command,env=environment,stdin=subprocess.DEVNULL)
        json.dump({"supervisor":os.getpid(),"root":child.pid,**evidence},receipt)
        receipt.write("\n")
        receipt.flush()
        os.fsync(receipt.fileno())
    status=child.wait()
    with prefix.with_suffix(".exit").open("x") as receipt:
        receipt.write(f"{status}\n")
    return status

if __name__ == "__main__": raise SystemExit(main(sys.argv[1:]))
