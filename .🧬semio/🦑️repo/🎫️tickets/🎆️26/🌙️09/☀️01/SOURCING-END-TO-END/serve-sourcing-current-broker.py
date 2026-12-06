from pathlib import Path
import json,os,subprocess,sys

def main(args):
    prefix=Path(args[0])
    command=["repo","./📜️script.ts","dev","playground","sourcing","react","prototype"]
    if len(args) > 1:
        command.extend(("--published-emitter",args[1]))
    environment=dict(os.environ,SEMIO_OFFLOAD="never",CARGO_BUILD_JOBS="1",SEMIO_COMPILER_PARALLELISM="1")
    with prefix.with_suffix(".launch.json").open("x") as receipt:
        child=subprocess.Popen(command,env=environment,stdin=subprocess.DEVNULL)
        json.dump({"supervisor":os.getpid(),"root":child.pid},receipt)
        receipt.write("\n")
        receipt.flush()
        os.fsync(receipt.fileno())
    status=child.wait()
    with prefix.with_suffix(".exit").open("x") as receipt:
        receipt.write(f"{status}\n")
    return status

if __name__ == "__main__": raise SystemExit(main(sys.argv[1:]))
