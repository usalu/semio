"""🩹️ Applies a ticket patch file by file to a tree: a file that already holds its part is left, a part that neither applies nor is held is named. usage: apply-per-file.py <tree> <patch> [--check]"""
import re, subprocess, sys

tree, path, check = sys.argv[1], sys.argv[2], "--check" in sys.argv[3:]
text = open(path, "rb").read()
starts = [m.start() for m in re.finditer(rb"(?m)^--- [^\n]*\n\+\+\+ ", text)]
failed = False
for start, end in zip(starts, starts[1:] + [len(text)]):
    part = text[start:end]
    name = part.split(b"\n")[1][4:].split(b"\t")[0].decode()
    run = lambda *flags: subprocess.run(["patch", "-p1", "-s", *flags], cwd=tree, input=part, capture_output=True).returncode == 0
    if run("-R", "-f", "--dry-run"):
        continue
    if not run("-N", "-f", "--dry-run"):
        print("DOES NOT APPLY", path.rsplit("/", 1)[-1], name)
        failed = True
        continue
    print("patch", path.rsplit("/", 1)[-1], name.split("📕️norm/")[-1])
    if not check:
        run("-N", "-f")
sys.exit(failed)
