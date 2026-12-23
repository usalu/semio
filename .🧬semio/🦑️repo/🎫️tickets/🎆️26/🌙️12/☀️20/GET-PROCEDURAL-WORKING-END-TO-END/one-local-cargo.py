"""🦀️ Compiles for all agents of this ticket, one local Cargo command at a time. An agent hands in a job and returns at once; one runner of the main session works through the jobs in the order of arrival, so a job survives the end of the agent's own command.

Usage: python3 one-local-cargo.py check|test <workspace folder> [<further cargo arguments>...]   hands in a job and prints its number
       python3 one-local-cargo.py wait <number>                                                   waits for the result and prints it
       python3 one-local-cargo.py list                                                            shows waiting, running and finished jobs
       python3 one-local-cargo.py run                                                             the runner, only for the main session
Results: 🗑️generated/jobs/<number>.result (errors, test results, exit code) and <number>.log (everything). No fleet machine takes Cargo work at the moment, so the offload is off and the whole memory grant serves local units. The idle graph service is stopped before each job, because it holds 1.5 GB; it starts again on demand. Cargo brings the lock file up to date itself, because manifests still change. A job runs in the tree that `ONE_LOCAL_CARGO_ROOT` or else the file 🗑️generated/capture-root names (a capture of `check-from-capture.py`, read per job), else in the live tree; before every job the warm lanes are renamed to that tree, and a capture gets no lock update. A run that ended only for lack of memory (code 75) is tried again, and so is one whose dependencies cannot be resolved because a peer's manifest is still on its way. Compiles and the local tests of `one-local-run.py` take turns: no test starts while a job holds `compiling.lock`, and after each job the tests get up to four minutes. `run` holds no capacity itself: while jobs are open it starts one `drain` inside one `repo capacity run`, whose grant every job inherits (it grows per unit), and the drain ends after 60 idle seconds, which gives the grant back. A job refused for capacity keeps no result and is tried again.
"""
import fcntl, json, os, re, signal, subprocess, sys, tempfile, time

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, *[".."] * 7))
generated = os.path.join(here, "🗑️generated")
jobs = os.path.join(generated, "jobs")
os.makedirs(jobs, exist_ok=True)


def job_root():
    """📸️ The tree the next job compiles: the capture named by the environment or by the capture-root file, else the live tree."""
    named = os.environ.get("ONE_LOCAL_CARGO_ROOT")
    pointer = os.path.join(generated, "capture-root")
    if not named and os.path.exists(pointer):
        named = open(pointer, encoding="utf8").read().strip()
    return named or root


def hold(tree):
    """🔒️ Records this runner as holder of the capture it compiles (`<base>/.holders/<id>/<pid>`, live while the process exists), so retention never removes a tree in use; earlier holds of this runner are given back."""
    base, identifier, mine = os.path.dirname(tree), os.path.basename(tree), os.environ.get("ONE_LOCAL_CARGO_HOLDER", str(os.getpid()))
    directory = os.path.join(base, ".holders", identifier)
    for other in os.listdir(os.path.dirname(directory)) if os.path.isdir(os.path.dirname(directory)) else []:
        if other != identifier:
            try:
                os.remove(os.path.join(base, ".holders", other, mine))
            except FileNotFoundError:
                pass
    os.makedirs(directory, exist_ok=True)
    open(os.path.join(directory, mine), "w").close()


def names(ending):
    return sorted(name[: -len(ending)] for name in os.listdir(jobs) if name.endswith(ending))


def open_jobs():
    """📥️ The jobs without a result, in the order in which they run; the first is chosen only directly before its start, so that jobs may be renamed until then."""
    return [name for name in names(".job") if not os.path.exists(os.path.join(jobs, name + ".result"))]


def attempt(arguments, log, tree):
    verb, workspace, *more = arguments
    manifest = os.path.join(tree, workspace, "Cargo.toml")
    if not os.path.exists(manifest):
        return 2, f"no {manifest}: name the workspace folder, for example 🧰️framework"
    keep = ["--keep-going"] if verb == "check" else ["--no-fail-fast"]
    command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--", verb, *keep, "--manifest-path", manifest, *more]
    building = sys.platform != "win32" and not subprocess.run(["pgrep", "-f", "start-build"], capture_output=True).returncode
    try:
        if not building:
            subprocess.run(["repo", "service", "host", "stop"], cwd=root, stdin=subprocess.DEVNULL, capture_output=True, timeout=60, env={**os.environ, "SEMIO_LANGUAGE": "en"})
    except subprocess.TimeoutExpired:
        print("the idle graph service did not stop within 60 s", flush=True)
    renamed = subprocess.run([sys.executable, "-I", os.path.join(here, "check-from-capture.py"), "rebase", tree], cwd=root, stdin=subprocess.DEVNULL, capture_output=True, text=True)
    if renamed.returncode or "[rebase-lanes]" not in renamed.stdout:
        return 2, f"the warm lanes could not be renamed to {tree}, so nothing was compiled:\n{renamed.stdout}{renamed.stderr}"
    with open(log, "w") as output:
        output.write(f"[one-local-cargo] tree {tree}\n{renamed.stdout}")
        output.flush()
        code = subprocess.run(command, cwd=root, stdout=output, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, env={**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never", "SEMIO_REPO_SELF_REINSTALL": "off"}).returncode
    return code, open(log, encoding="utf8", errors="replace").read()


def lock_update(arguments):
    """🔏️ Resolves the lock file of the job's workspace again, after a peer's manifest or lock arrived in between; manifests still on their way are bridged."""
    manifest = os.path.join(root, arguments[1], "Cargo.toml")
    subprocess.run([sys.executable, "-I", os.path.join(here, "bridge-crates.py"), root], stdin=subprocess.DEVNULL)
    subprocess.run(["repo", "cargo", "--store=shared", "--configuration=prototype", "--", "update", "--workspace", "--manifest-path", manifest], cwd=root, stdin=subprocess.DEVNULL, capture_output=True, env={**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never", "SEMIO_REPO_SELF_REINSTALL": "off"})


def tests_running():
    """🧪️ Whether a run of `one-local-run.py` holds one of the test slots."""
    for name in ("semio-procedural-local-run.lock", "semio-procedural-local-run-1.lock", "semio-procedural-local-run-2.lock"):
        with open(os.path.join(tempfile.gettempdir(), name), "w") as lock:
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                return True
    return False


def let_swap_settle(seconds):
    """🧊️ Waits until macOS holds less than 6 GB in swap, at most the given time, so that no compile starts on a full machine; system services alone keep about 4 GB there."""
    end = time.time() + seconds
    while sys.platform == "darwin" and time.time() < end:
        used = re.search(r"used = ([0-9]+)", subprocess.run(["sysctl", "-n", "vm.swapusage"], capture_output=True, text=True).stdout)
        if int(used[1]) < 6000:
            return
        say_waiting(f"swap holds {int(used[1])} MB, a compile starts below 3000 MB")
        time.sleep(5)


def let_tests_finish(seconds):
    """⏳️ Waits until no local test runs, at most the given time."""
    end = time.time() + seconds
    while tests_running() and time.time() < end:
        time.sleep(3)


def refused(code, text):
    """🚧️ Whether a run ended because the machine gave no memory: never a result of the job."""
    return code != 0 and (code == 75 or "Capacity execution failed" in text or "NOT RUN (capacity" in text or "exit status: 75" in text)


said, waited = [0.0], [0.0, 0.0]


def event_daemon_footprint():
    """👣️ The memory footprint of fseventsd as `top` reports it on macOS; `ps` shows only the resident part."""
    if sys.platform != "darwin":
        return ""
    pid = subprocess.run(["pgrep", "-x", "fseventsd"], capture_output=True, text=True).stdout.split()
    if not pid:
        return ""
    rows = subprocess.run(["top", "-l", "1", "-pid", pid[0], "-stats", "mem"], capture_output=True, text=True).stdout.split()
    return f"; fseventsd footprint {rows[-1]}" if rows else ""


def say_waiting(text):
    """📣️ One waiting line per minute, with the footprint of fseventsd once a wait lasts longer than two minutes."""
    now = time.time()
    if now - waited[1] > 90:
        waited[0] = now
    waited[1] = now
    if now - said[0] >= 60:
        said[0] = now
        print(f"WAITING {time.strftime('%H:%M:%S')} {text}{event_daemon_footprint() if now - waited[0] > 120 else ''}", flush=True)


def report_signals():
    """📡️ Says when a signal ends this runner or its drain; macOS gives Python no sender, so the parent process is named."""
    def ended(number, _frame):
        print(f"[one-local-cargo] {time.strftime('%H:%M:%S')} received {signal.Signals(number).name} (sender unknown, parent pid {os.getppid()})", flush=True)
        sys.exit(128 + number)

    signal.signal(signal.SIGTERM, ended)


def warden_cancelled(code, since):
    """🛡️ The reason of a warden cancellation since `since` that explains exit 143 or 137, else None: such an end is never a result of the job."""
    if code not in (143, 137, -15, -9):
        return None
    base = os.path.expanduser("~/Library/Caches/semio/host-capacity")
    for folder in ("stop-requests", os.path.join("warden", "cancelled")):
        try:
            names_ = os.listdir(os.path.join(base, folder))
        except OSError:
            continue
        for name in names_:
            path = os.path.join(base, folder, name)
            try:
                if os.path.getmtime(path) >= since:
                    text = open(path, encoding="utf8", errors="replace").read()
                    if "warden-cancel" in text or folder.startswith("warden"):
                        return text[:300].replace("\n", " ")
            except OSError:
                continue
    return None


def swap_ins():
    found = re.search(r"Swapins:\s+(\d+)", subprocess.run(["vm_stat"], capture_output=True, text=True).stdout)
    return int(found[1]) if found else 0


def let_pressure_pass():
    """🧘️ Waits on macOS until the kernel reports normal memory pressure and swap-ins stay below 1000 pages in 10 s."""
    while sys.platform == "darwin":
        before = swap_ins()
        time.sleep(10)
        level = subprocess.run(["sysctl", "-n", "kern.memorystatus_vm_pressure_level"], capture_output=True, text=True).stdout.strip()
        if level == "1" and swap_ins() - before < 1000:
            return
        say_waiting(f"memory pressure level {level}")


def drain():
    report_signals()
    idle = time.time()
    while True:
        if not open_jobs():
            if time.time() - idle > 60:
                return
            time.sleep(2)
            continue
        idle = time.time()
        compiling = open(os.path.join(jobs, "compiling.lock"), "w")
        fcntl.flock(compiling, fcntl.LOCK_EX)
        let_tests_finish(90)
        let_swap_settle(600)
        waiting = open_jobs()
        if not waiting:
            compiling.close()
            continue
        job, started = waiting[0], time.time()
        arguments = json.load(open(os.path.join(jobs, job + ".job"), encoding="utf8"))
        log = os.path.join(jobs, job + ".log")
        tree = job_root()
        if tree != root:
            if os.path.isdir(tree):
                hold(tree)
            if not os.path.isdir(os.path.join(tree, "🌎️hub")):
                print(f"PAUSED {job}: the capture {tree} is missing; take a new one or correct 🗑️generated/capture-root", flush=True)
                compiling.close()
                return
        for round_number in range(1, 7):
            print(f"START {job} round {round_number}: {' '.join(arguments)}", flush=True)
            attempted = time.time()
            code, text = attempt(arguments, log, tree)
            blocks = re.findall(r"^error(?:\[E\d+\])?:.*(?:\n(?!warning|error|\s*Compiling|\s*Checking|\[).*){0,14}", text, re.M)
            real = [block for block in blocks if "could not compile" not in block]
            if code == 2 and re.search(r"has no manifest|failed to get|still lacks \d+ crates|--locked was passed", text):
                time.sleep(20)
                if tree == root:
                    lock_update(arguments)
                continue
            if code == 0 or real or "NOT RUN (capacity" not in text and "exit status: 75" not in text:
                break
        reason = None if real else warden_cancelled(code, attempted)
        if reason:
            print(f"WAITING {time.strftime('%H:%M:%S')} {job}: the host warden cancelled it (exit {code}), it stays queued until the pressure has passed: {reason}", flush=True)
            compiling.close()
            let_pressure_pass()
            continue
        if not real and refused(code, text):
            say_waiting(f"{job}: the machine refused the memory; it stays queued and is tried again every 20 s")
            compiling.close()
            time.sleep(20)
            continue
        tests = re.findall(r"^test result:.*|^test .* FAILED$", text, re.M)
        end = f"[one-local-cargo] job {job} {' '.join(arguments)} exit {code} after {time.time() - started:.0f} s, {len(real)} error(s), log {log}, tree {tree}"
        with open(os.path.join(jobs, job + ".part"), "w", encoding="utf8") as output:
            output.write("\n\n".join(blocks[:60]) + "\n" + "\n".join(tests[-80:]) + ("\n" + text if code == 2 and not blocks else "") + "\n" + end + "\n")
        os.replace(os.path.join(jobs, job + ".part"), os.path.join(jobs, job + ".result"))
        print(f"DONE {job} exit {code}, {len(real)} errors, {len(tests)} test lines: {' '.join(arguments)}", flush=True)
        compiling.close()
        time.sleep(12)
        let_tests_finish(150)
        idle = time.time()


def run():
    report_signals()
    with open(os.path.join(jobs, "runner.lock"), "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        command = ["repo", "capacity", "run", f"--memory={os.environ.get('ONE_LOCAL_CARGO_GRANT', '600')}", "--cpu=3", "--", sys.executable, os.path.abspath(__file__), "drain"]
        while True:
            if not open_jobs():
                time.sleep(2)
                continue
            environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_REPO_SELF_REINSTALL": "off", "ONE_LOCAL_CARGO_HOLDER": str(os.getpid())}
            child = subprocess.Popen(command, cwd=root, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=environment, text=True, errors="replace")
            denied = False
            for line in child.stdout:
                if line.startswith(("START ", "DONE ", "WAITING ", "PAUSED ", "[one-local-cargo]")):
                    print(line, end="", flush=True)
                denied = denied or "Capacity execution failed" in line
            code = child.wait()
            if code in (130, 143, -2, -15):
                print(f"[one-local-cargo] {time.strftime('%H:%M:%S')} the drain was ended from outside (exit {code})", flush=True)
            if denied or code == 75:
                say_waiting("the machine refused the runner's grant; asking again in 20 s")
                time.sleep(20)
            else:
                print(f"[one-local-cargo] the grant is given back (exit {code})", flush=True)
                time.sleep(20 if code else 5)


verb = sys.argv[1]
if verb == "run":
    run()
elif verb == "drain":
    drain()
elif verb == "list":
    for name in names(".job"):
        result = os.path.join(jobs, name + ".result")
        state = open(result, encoding="utf8").read().strip().splitlines()[-1] if os.path.exists(result) else "running" if os.path.exists(os.path.join(jobs, name + ".log")) else "waiting"
        print(name, " ".join(json.load(open(os.path.join(jobs, name + ".job"), encoding="utf8"))), "|", state)
elif verb == "wait":
    result = os.path.join(jobs, sys.argv[2] + ".result")
    while not os.path.exists(result):
        time.sleep(3)
    print(open(result, encoding="utf8").read())
else:
    number = f"{time.strftime('%H%M%S')}-{os.getpid()}"
    with open(os.path.join(jobs, number + ".new"), "w", encoding="utf8") as output:
        json.dump(sys.argv[1:], output, ensure_ascii=False)
    os.replace(os.path.join(jobs, number + ".new"), os.path.join(jobs, number + ".job"))
    print(number)
