"""Compare pinned Bun, the repository build route and native warm preparation on evaluation arguments."""
from pathlib import Path
import os
import subprocess
import sys

gateway, native = map(Path, sys.argv[1:])
route = ["tools","exec","--light","bun","--"]
bun = subprocess.check_output([gateway, *route, "-e", "process.stdout.write(process.execPath)"], text=True)
program = "process.stdout.write(JSON.stringify(process.argv.slice(1)));process.stderr.write('fixture');process.exitCode=19"
cases = [
    ["-e", "process.stdout.write(process.argv.at(-1))", "challenge"],
    ["--eval", program, "", "space arg", "🌐"],
    ["-e", program, "--", "--version", "-v"],
    ["-p", "JSON.stringify(process.argv.slice(1))", "print arg"],
    ["--print", "JSON.stringify(process.argv.slice(1))", "head", "--", "--preload=literal"],
]
def run(command):
    result = subprocess.run(command, capture_output=True, timeout=15)
    return result.returncode, result.stdout, result.stderr

for tail in cases:
    expected = run([bun,*tail])
    for owner in (gateway,native):
        actual = run([owner,*route,*tail])
        assert actual == expected, (tail,owner,actual,expected)
assert run([native,*route,"-e","1","--preload","not-loaded.ts"]) == (75,b"",b"")
print("Five real evaluation or print commands matched both streams and status across three implementations; an option-bearing invocation stayed with the existing owner.")
