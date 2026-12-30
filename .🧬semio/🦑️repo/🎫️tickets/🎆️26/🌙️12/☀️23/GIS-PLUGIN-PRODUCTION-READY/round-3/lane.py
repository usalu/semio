"""🚦️ The one compile lane of round 3: waits its turn, takes the named live paths into ~/.g/next and builds one package for the browser there. Usage (any folder): python3 -I lane.py <package> [<live path prefix to take over>…]"""
import fcntl, os, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
live = os.path.abspath(os.path.join(here, "../../../../../../../.."))
site = os.path.join(here, "../site")
home = os.path.expanduser("~/.g")
if __name__ == "__main__" and len(sys.argv) > 1:
    package, paths = sys.argv[1], sys.argv[2:]
    with open(os.path.join(home, "next.turn"), "a+") as turn:
        print("waiting for the lane", flush=True)
        fcntl.flock(turn, fcntl.LOCK_EX)
        if paths:
            subprocess.run(["python3", os.path.join(site, "clone.py"), os.path.join(home, "next"), *paths], cwd=live, check=True)
        environment = {**os.environ, "GIS_COPY": f"{home}/next", "GIS_CARGO_HOME": f"{home}/cargo-home", "GIS_TARGET": f"{home}/target-next", "GIS_BUILD_CORES": "4", "GIS_FIXED_CORES": "1"}
        command = ["sh", os.path.join(site, "plain-cargo.sh"), "build", "--release", "--keep-going", "--config", f"{home}/release.toml", "-p", package, "--target", "wasm32-wasip2", "--manifest-path", "🌎️hub/Cargo.toml"]
        result = subprocess.run(command, cwd=site, env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
    lines = result.stdout.splitlines()
    errors = [index for index, line in enumerate(lines) if line.startswith("error")]
    shown = [line for index in errors for line in lines[index:index + 14]] if errors else lines[-6:]
    print("\n".join(line[:220] for line in shown[:160]))
    print("exit", result.returncode)
    sys.exit(result.returncode)
