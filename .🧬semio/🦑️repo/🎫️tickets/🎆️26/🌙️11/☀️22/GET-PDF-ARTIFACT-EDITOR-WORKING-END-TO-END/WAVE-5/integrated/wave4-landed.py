"""🔎️ Whether wave 4 is in a tree: the hunks of wave4.patch inside the PDF plugin reverse cleanly. Its framework files are left out, because the note session's set changes four of them on top. wave4-landed.py <tree> exits 0 when it is."""
import os, re, subprocess, sys
WAVE4 = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "WAVE-4", "integrated", "wave4.patch")
def landed(tree):
    text = open(WAVE4, "rb").read()
    parts = re.split(rb"(?m)^(?=--- (?:a/|/dev/null)[^\n]*\n\+\+\+ )", text)
    own = b"".join(p for p in parts if b"\n+++ b/" in p and "📖️pdf/".encode() in p.split(b"\n")[1])
    return subprocess.run(["patch", "-p1", "-F0", "--batch", "-R", "--forward", "--dry-run", "-d", tree], input=own, capture_output=True).returncode == 0
if __name__ == "__main__": sys.exit(0 if landed(sys.argv[1]) else 1)
