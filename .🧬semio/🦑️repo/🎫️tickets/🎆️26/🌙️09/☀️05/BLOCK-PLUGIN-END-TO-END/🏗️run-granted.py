"""🎫️ Runs one heavy step under a capacity grant and keeps the request at top priority until it is admitted: run-granted.py <grant MB> -- <command...>"""
import os, re, subprocess, sys, time

ROOT = "/Users/ueli/Documents/semio"


def repo(*arguments):
    try:
        return subprocess.run(["repo", *arguments], cwd=ROOT, capture_output=True, text=True, timeout=120).stdout
    except subprocess.TimeoutExpired:
        return ""


def main():
    grant, command = sys.argv[1], sys.argv[3:]
    marker = f"/private/tmp/claude-501/s/068211072079/scratchpad/evidence-c/granted-{os.getpid()}"
    wrapped = ["/bin/bash", "-c", 'touch "$0"; exec "$@"', marker, *command]
    queued = subprocess.Popen(["repo", "capacity", "run", f"--memory={grant}", "--cpu=1", "--", *wrapped], cwd=ROOT, env={**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never"})
    since = time.time()
    while queued.poll() is None and not os.path.exists(marker):
        time.sleep(10)
        for identity in re.findall(rf"waiting (\S+) command: wants 1 job\(s\), {grant} MB", repo("capacity", "status")):
            repo("scheduler", "prioritize", identity, "--priority=top")
        for key in re.findall(rf"(capacity run#[0-9a-f]{{64}}) \[[^\]]*\] (?:\[[^\]]*\] )?{grant} MB", repo("scheduler", "status")):
            repo("scheduler", "prioritize", key, "--priority=top")
    print(f"[granted {grant} MB after {int(time.time() - since)}s: {os.path.basename(command[-1])}]", flush=True)
    code = queued.wait()
    if os.path.exists(marker):
        os.remove(marker)
    print(f"[{os.path.basename(command[-1])} exit {code}]", flush=True)
    return code


if __name__ == "__main__":
    sys.exit(main())
