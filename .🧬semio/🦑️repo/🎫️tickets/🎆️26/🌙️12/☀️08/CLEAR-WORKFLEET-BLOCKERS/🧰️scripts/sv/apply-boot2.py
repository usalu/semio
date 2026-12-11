#!/usr/bin/env python3
"""Lane SV part 3: the boot self-test bounds scale with the measured load (no fixed wall-clock early window); bootVersionV1 13 -> 14. usage: apply-boot2.py --module <shared-worktree dir> [--check]"""
import argparse, os, sys
parser = argparse.ArgumentParser(); parser.add_argument("--module", required=True); parser.add_argument("--check", action="store_true"); args = parser.parse_args()
mjs = os.path.join(args.module, "🔁️replica", "🥾️entry", "🟨️.mjs")
text = open(mjs, encoding="utf8").read(); new = text
def once(old, rep, marker):
    global new
    if marker in new: return
    if new.count(old) != 1: sys.exit(f"anchor not unique/found ({new.count(old)}): {old[:80]!r}")
    new = new.replace(old, rep)
once("export const bootVersionV1=13;", "export const bootVersionV1=14;", "bootVersionV1=14")
once('import {homedir,tmpdir} from "node:os";', 'import {cpus,homedir,loadavg,tmpdir} from "node:os";', "import {cpus,homedir,loadavg")
once("/** 🧪️ Proves this boot program on throwaway directories", """/** ⚖️ The factor (1 to 10) by which the self-test bounds grow on a loaded machine: the one-minute load average per core, rounded up. A start that needs three seconds on an idle machine needs more on one that runs a fleet of builds, and the self-test must judge the program, not the load. */
export function selfTestScaleV1(load=loadavg()[0],cores=cpus().length){return Math.min(10,Math.max(1,Math.ceil(load/Math.max(1,cores))));}

/** 🧪️ Proves this boot program on throwaway directories""", "export function selfTestScaleV1")
once("export async function selfTestV1(){\n const base=", "export async function selfTestV1(options={}){\n const scale=options.scale??selfTestScaleV1(),base=", "options.scale??selfTestScaleV1()")
once("const relative=\"m\",limits={...limitsV1({}),earlyMs:3000,readyMs:8000,graceMs:3000,pollMs:20,backoffMs:20,backoffMaxMs:40,refuseMs:60_000};", "const relative=\"m\",limits={...limitsV1({}),earlyMs:3000*scale,readyMs:8000*scale,graceMs:3000*scale,pollMs:20,backoffMs:20,backoffMaxMs:40,refuseMs:60_000};", "earlyMs:3000*scale")
once("const end=Date.now()+20_000;", "const end=Date.now()+20_000*scale;", "20_000*scale")
once('new Promise(done=>setTimeout(()=>done("timeout"),15_000))', 'new Promise(done=>setTimeout(()=>done("timeout"),15_000*scale))', "15_000*scale")
if args.check: print("check ok:", new != text); sys.exit(0)
if new != text:
    t = f"{mjs}.sv-{os.getpid()}.tmp"; open(t, "w", encoding="utf8").write(new); os.replace(t, mjs)
print("applied" if new != text else "unchanged")
