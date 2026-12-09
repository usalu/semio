"""🧹️ Oracle adapter of the scratch case: the pid-named scratch directories are written with the Python standard library, the units and ages the ledger declares decide which of them go, they are removed with `shutil`, and DeepDiff names the entries of the snapshot that disappeared.

@see https://zepworks.com/deepdiff/current/diff.html
@see ./🥒️.feature
"""
import json
import os
import re
import shutil
import time

from deepdiff import DeepDiff

from semio_repo_test import Adapter, Outcome

VECTORS = "shared://🧹️scratch/🔣️.json"
LEDGER = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json"
PROTOCOL = "🧰️framework/🔨️modules/🏃️process/🧹️scratch/🔣️.json"


def declared(ctx):
    with open(os.path.join(ctx.repo_root, PROTOCOL), encoding="utf-8") as handle:
        protocol = json.load(handle)
    with open(os.path.join(ctx.repo_root, LEDGER), encoding="utf-8") as handle:
        area = next(row for row in json.load(handle)["areas"] if row["id"] == protocol["area"])
    return protocol, area["collect"]


def snapshot(base):
    sizes = {}
    for name in sorted(os.listdir(base)):
        total = 0
        for folder, _, files in os.walk(os.path.join(base, name)):
            total += sum(os.stat(os.path.join(folder, file)).st_size for file in files)
        sizes[name] = total
    return sizes


def recency(path):
    newest = os.stat(path).st_mtime
    for folder, _, files in os.walk(path):
        newest = max([newest, os.stat(folder).st_mtime] + [os.stat(os.path.join(folder, file)).st_mtime for file in files])
    return newest


def sweep(ctx):
    document = json.loads(ctx.input_bytes(VECTORS))
    protocol, collect = declared(ctx)
    units = re.compile(collect["units"].replace("(?<", "(?P<"))
    live = set(document["livePids"])
    now = time.time()
    base = os.path.join(ctx.work_dir, ctx.scenario["id"], protocol["root"], protocol["directory"])
    shutil.rmtree(os.path.dirname(os.path.dirname(base)), ignore_errors=True)
    os.makedirs(base)
    for entry in document["entries"]:
        directory = os.path.join(base, entry["name"])
        os.makedirs(directory)
        payload = os.path.join(directory, "payload.bin")
        with open(payload, "wb") as handle:
            handle.write(b"x" * entry["bytes"])
        stamp = now - entry["ageMs"] / 1000
        os.utime(payload, (stamp, stamp))
        os.utime(directory, (stamp, stamp))
    before = snapshot(base)
    planned = []
    for name in before:
        unit = units.search(name)
        age = (now - recency(os.path.join(base, name))) * 1000
        if unit is not None and int(unit.group("pid")) not in live and age >= collect["unusedAgeMs"] and age >= collect["quietMs"]:
            planned.append(name)
    return base, before, planned


def apply(base, before, planned):
    for name in planned:
        shutil.rmtree(os.path.join(base, name))
    after = snapshot(base)
    return sorted(DeepDiff(before, after).affected_root_keys), sorted(after)


def dead_owners(ctx):
    base, before, planned = sweep(ctx)
    removed, _ = apply(base, before, planned)
    return Outcome({"removed": removed, "planned": sorted(planned)})


def live_owners(ctx):
    base, before, planned = sweep(ctx)
    _, kept = apply(base, before, planned)
    return Outcome({"kept": kept})


def dry_run(ctx):
    _, before, planned = sweep(ctx)
    return Outcome({"planned": sorted(planned), "remainingAfterDryRun": sorted(before), "before": sorted(before)})


def adapter():
    return (
        Adapter("python")
        .oracle("dead-owners-old-scratch-goes", dead_owners)
        .oracle("live-owners-scratch-stays", live_owners)
        .oracle("dry-run-removes-nothing", dry_run)
    )
