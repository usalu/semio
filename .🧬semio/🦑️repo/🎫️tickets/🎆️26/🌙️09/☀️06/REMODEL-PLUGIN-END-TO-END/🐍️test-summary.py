"""📋️ Prints the result lines and the first message of every failed test of one libtest log. Usage: python3 -I test-summary.py <log>"""
import re
import sys

text = open(sys.argv[1], errors="replace").read()
for line in re.findall(r"^(?:test result|error(?:\[|:)|.*overflowed its stack|failed test binaries).*", text, re.M)[-30:]:
    print(line[:240])
print(len(re.findall(r"\.\.\. ok", text)), "ok")
for match in re.finditer(r"thread '([^']+)' \(\d+\) panicked at ([^\n]+)\n((?:(?!note:|\n|stack backtrace).*\n){1,5})", text):
    print("##", match[1].split("::")[-1], "@", match[2][-60:])
    print("  ", match[3].strip()[:420].replace("\n", " | "))
