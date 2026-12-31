"""🧱️ Stands beside open-for-units.py and ends that watcher, which then sets the mark itself, as soon as one of the named limits breaks. Always: the readiness record names `dependencies` as failing, or partition `d` has lost its image (two readings each). By name: rounds=<s> two sync rounds in a row that long; swap=<MB> more swap in two readings; attest=<s> an attestation older than that in two readings; waiting=<s> requests of the machine's own waiting for that long without a gap; backlog=<n> more entries than that still to be taken in, and not fewer after five minutes; sandbox=full the worker registered with another confinement (asked once a minute). Ends with the watcher. Usage, from the checkout root on the hub: python3 -I close-early-2.py <worker> <process number of the watcher> <log> [<name>=<value>...]; --test runs its cases."""
import json, os, signal, subprocess, sys, time

STAGE = "dependencies"


def failing(record):
    degraded = record.get("degraded") or {}
    held = [row.get("stage") for row in record.get("holds") or []]
    named = [degraded.get("stage"), *held, *(degraded.get("missing") or []), *(degraded.get("skippedStages") or [])]
    return record.get("state") != "ready" and record.get("stage") == STAGE or STAGE in named


def lost(partitions):
    store = next((row.get("store") or {} for row in partitions if row.get("name") == "d"), {})
    return store.get("receipt") == "missing" or store.get("backing") == "image" and store.get("mounted") is False


class Judge:
    def __init__(self, limits):
        self.limits, self.count, self.slow, self.last, self.since, self.mark = limits, {}, 0, None, None, None

    def why(self, now, ready, partitions, turn, swap, attested, waiting, incoming, confinement):
        limit = self.limits.get
        if turn != self.last:
            self.last, self.slow = turn, self.slow + 1 if "rounds" in self.limits and turn / 1000 >= float(limit("rounds")) else 0
        grown = False
        if "backlog" not in self.limits or incoming <= float(limit("backlog")):
            self.mark = None
        elif self.mark is None:
            self.mark = (now, incoming)
        elif now - self.mark[0] >= 300:
            grown, self.mark = incoming >= self.mark[1], (now, incoming)
        self.since = None if waiting == 0 else self.since if self.since is not None else now
        twice = {"the partition d has lost its image": lost(partitions), "its readiness record shows the stage dependencies failing": failing(ready)}
        if "swap" in self.limits:
            twice[f"swap above {limit('swap')} MB"] = swap > float(limit("swap"))
        if "attest" in self.limits:
            twice[f"its attestation is older than {limit('attest')} s"] = now - attested > float(limit("attest"))
        for reason, holds in twice.items():
            self.count[reason] = self.count.get(reason, 0) + 1 if holds else 0
        reasons = [reason for reason in twice if self.count[reason] >= 2]
        if "sandbox" in self.limits and confinement is not None and confinement != limit("sandbox"):
            reasons.append(f"its worker runs with confinement {confinement}")
        if grown:
            reasons.append(f"its backlog is above {limit('backlog')} and did not shrink in five minutes")
        if self.slow >= 2:
            reasons.append(f"two sync rounds in a row of {limit('rounds')} s or longer")
        if "waiting" in self.limits and self.since is not None and now - self.since >= float(limit("waiting")):
            reasons.append(f"its own requests have waited for {limit('waiting')} s")
        return reasons[0] if reasons else None


def confinement(worker):
    try:
        text = subprocess.run([os.path.expanduser("~/.local/bin/repo"), "remote-execution", "status", "--language=en"], capture_output=True, text=True, timeout=30, env={**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off"}).stdout
        rows, found = [json.loads(text[text.index("{"):])], []
        while rows:
            row = rows.pop()
            if isinstance(row, dict):
                if row.get("origin") == worker and "confinement" in row:
                    found.append(row["confinement"])
                rows.extend(row.values())
            elif isinstance(row, list):
                rows.extend(row)
        return next((value for value in found if value != "full"), found[0] if found else None)
    except (OSError, ValueError, subprocess.SubprocessError):
        return None


def test():
    good = {"state": "ready", "stage": None, "degraded": {"stage": "native", "missing": None, "skippedStages": ["tools"]}, "holds": [{"stage": "native"}]}
    fine = [{"name": "d", "store": {"receipt": "readable", "backing": "folder", "mounted": False}}]
    limits = {"rounds": "90", "swap": "3000", "attest": "300", "waiting": "300", "backlog": "1000", "sandbox": "full"}
    base = {"ready": good, "partitions": fine, "turn": 1000, "swap": 500, "attested": 1000, "waiting": 0, "incoming": 0, "confinement": "full"}

    def play(*steps):
        judge = Judge(limits)
        return [judge.why(now, **{**base, "attested": now, **change}) for now, change in steps]

    slow = lambda turn: {"turn": turn}
    assert play((1000, slow(89000)), (1010, slow(95000)), (1020, slow(95000)), (1030, slow(80000)), (1040, slow(91000))) == [None] * 5
    cases = {
        "two sync rounds": ((1000, slow(90000)), (1010, slow(91000))),
        "swap above 3000": ((1000, {"swap": 3001}), (1010, {"swap": 3001})),
        "attestation is older": ((1000, {"attested": 699}), (1010, {"attested": 699})),
        "own requests": ((1000, {"waiting": 1}), (1300, {"waiting": 2})),
        "did not shrink": ((1000, {"incoming": 1200}), (1300, {"incoming": 1200})),
        "lost its image": ((1000, {"partitions": [{"name": "d", "store": {"receipt": "missing"}}]}),) * 2,
        "dependencies failing": ((1000, {"ready": {"state": "backoff", "stage": STAGE}}),) * 2,
    }
    for word, steps in cases.items():
        first, second = play(*steps)
        assert first is None and word in second, word
    assert "confinement none" in play((1000, {"confinement": "none"}))[0] and play((1000, {"confinement": None})) == [None]
    assert play((1000, {"waiting": 1}), (1200, {"waiting": 0}), (1210, {"waiting": 1}), (1400, {"waiting": 1})) == [None] * 4
    assert play((1000, {"swap": 3001}), (1010, {}), (1020, {"swap": 3001})) == [None] * 3
    assert play((1000, {"incoming": 3000}), (1300, {"incoming": 2000}), (1500, {"incoming": 2400}), (1600, {"incoming": 1500})) == [None] * 4, "it shrinks"
    assert play((1000, {"incoming": 3000}), (1200, {"incoming": 900}), (1250, {"incoming": 3100}), (1500, {"incoming": 3100})) == [None] * 4, "a new wave counts anew"
    print("all pass")


def main(worker, pid, log, *named):
    limits = dict(item.split("=", 1) for item in named)
    if set(limits) - {"rounds", "swap", "attest", "waiting", "backlog", "sandbox"}:
        sys.exit("unknown limit")
    judge, base, asked, answer = Judge(limits), f"/Users/Shared/semio-store/v1/origins/{worker}/", 0, None

    def load(name):
        with open(base + name, encoding="utf8") as handle:
            return json.load(handle)

    while True:
        try:
            os.kill(int(pid), 0)
        except OSError:
            return
        if "sandbox" in limits and time.time() - asked >= 60:
            asked, answer = time.time(), confinement(worker)
        try:
            reason = judge.why(time.time(), load("ready.json"), load("partitions.json")["partitions"], load("activity.json")["turnMs"], load("memory.json")["host"]["swapUsedMegabytes"], load("attest.json")["wallMs"] / 1000, sum(row["priority"] != "lent" for row in load("waiters.json")["longest"]), load("attest.json")["queue"]["incoming"], answer)
        except (OSError, ValueError, KeyError):
            reason = None
        if reason:
            with open(log, "a", encoding="utf8") as handle:
                handle.write(time.strftime("%Y-%m-%dT%H:%M:%S ") + f"{reason}: ends the watcher\n")
            os.kill(int(pid), signal.SIGTERM)
            return
        time.sleep(10)


test() if sys.argv[1:] == ["--test"] else main(*sys.argv[1:])
