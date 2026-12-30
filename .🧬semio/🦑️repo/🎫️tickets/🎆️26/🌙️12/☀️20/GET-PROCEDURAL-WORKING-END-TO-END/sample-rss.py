"""📏️ Samples every 2 s the resident memory of the compiler, linker and component tools of this Mac and keeps the largest value per tool and crate, so a link's measured need can be told from the broker's estimate. Ends when release.sh ends. Usage: python3 sample-rss.py <output file>"""
import os, re, subprocess, sys, time
peaks, tools = {}, re.compile(r"(rustc|rust-lld|wasm-component-ld|wasm-opt|wasm-tools|jco)\b")
while subprocess.run(["pgrep", "-f", "second-build/release\\.sh"], capture_output=True).returncode == 0:
    grown = False
    for line in subprocess.run(["ps", "-Ao", "rss=,command="], capture_output=True, text=True, errors="replace").stdout.splitlines():
        rss, _, command = line.strip().partition(" ")
        found = tools.search(command)
        if not found or not rss.isdigit() or int(rss) < 300000 or command.lstrip().startswith(("bun ", "/bin/")):
            continue
        crate = re.search(r"--crate-name (\S+)", command)
        key, size = f"{found.group(1)} {crate.group(1) if crate else ''}".strip(), int(rss) // 1024
        if size > peaks.get(key, 0):
            peaks[key], grown = size, True
    if grown:
        with open(sys.argv[1], "w", encoding="utf-8") as out:
            out.write("".join(f"{size} MB {key}\n" for key, size in sorted(peaks.items(), key=lambda row: -row[1])))
    time.sleep(2)
