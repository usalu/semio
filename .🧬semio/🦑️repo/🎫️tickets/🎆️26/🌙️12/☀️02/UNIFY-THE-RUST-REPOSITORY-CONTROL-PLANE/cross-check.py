"""🧭 Check the CLI and its native dependencies against both desktop targets."""
import os, subprocess, sys
from pathlib import Path
ticket=Path(__file__).resolve().parent
root=next(p for p in ticket.parents if (p/'Cargo.toml').exists())
generated=ticket/'🗑️generated'
cargo=Path(os.environ['SEMIO_CROSS_CARGO'])
for target in sys.argv[1:]:
    env=dict(os.environ,CARGO_HOME=str(root/'.cache/b/r/m/cargo/home'),RUSTC=str(cargo.with_name('rustc')),CARGO_BUILD_JOBS='1',CARGO_TARGET_DIR=str(generated/('cross-'+target)),CARGO_PROFILE_DEV_DEBUG='0')
    lockfile = generated / os.environ.get("SEMIO_TICKET_LOCK", "lock") / "Cargo.lock"
    args=[cargo,'--config',f"resolver.lockfile-path='{lockfile}'",'check','--manifest-path',root/'Cargo.toml','--target',target,'-p','semio-framework-repo-cli','--bin','repo','--offline']
    for attempt in range(10):
        with (generated/('check-'+target+'.log')).open('wb') as log:
            result=subprocess.run(args,cwd='/tmp',env=env,stdout=log,stderr=subprocess.STDOUT)
        print(target,'attempt',attempt+1,'code',result.returncode,flush=True)
        if result.returncode==0:break
        if result.returncode not in (-9,-15):sys.exit(1)
    else:sys.exit(1)
