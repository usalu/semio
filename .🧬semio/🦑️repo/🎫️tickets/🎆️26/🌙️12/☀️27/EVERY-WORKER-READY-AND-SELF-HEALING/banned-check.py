"""Refuses (exit 75) a list of test files that names one from the main session's `banned-tests.md`; an unreadable list refuses too. Arguments: the test files."""
import os,re,sys
f=os.path.normpath(os.path.dirname(os.path.abspath(__file__))+"/../../☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/banned-tests.md")
k=lambda t:t.replace("\ufe0f","")
B=[k(x) for l in open(f,encoding="utf-8") if l.startswith("| `") for x in re.findall(r"`([^`]+)`",l.split("|")[1]) if "🧪" in x]
if len(B)<5: print("banned-tests.md could not be read / nicht lesbar");sys.exit(75)
hit=[(p[-90:],b) for p in sys.argv[1:] for b in B if b in k(p)]
for p,b in hit: print("banned / gesperrt:",p,"by",b)
print(f"{len(sys.argv)-1} files checked against {len(B)} bans");sys.exit(75 if hit else 0)
