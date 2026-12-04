"""💤️ Third wave: swaps the owner-pool runner's leaky default sleep for `sleepUnlessAborted`, fails closed when the text is not found exactly once."""
import os,sys
F=os.path.join(sys.argv[1],"🛍️products","🦑️repo","🔨️modules","📚️library","🏗️build","🕸️graph","📥️inference","📦️project-nodes","🌐️owner-pool","🏃️runner","🟨️.mjs")
OLD='const defaultSleep = (milliseconds, signal) => new Promise(done => { const timer = setTimeout(done, milliseconds); signal?.addEventListener("abort", () => { clearTimeout(timer); done(); }, { once: true }); });\n'
ANCHOR='import{machinePathV1}from"../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";\n'
IMPORT='import { sleepUnlessAborted } from "../../../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";\n'
text=open(F,encoding="utf8").read()
for needle in (OLD,ANCHOR):
    if text.count(needle)!=1:sys.exit(f"expected one match of {needle[:60]!r}, found {text.count(needle)}")
if text.count("defaultSleep")!=2:sys.exit(f"expected defaultSleep twice, found {text.count('defaultSleep')}")
text=text.replace(OLD,"").replace(ANCHOR,ANCHOR+IMPORT).replace("defaultSleep","sleepUnlessAborted")
if not os.path.isfile(os.path.join(os.path.dirname(F),"../../../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts")):sys.exit("import does not resolve")
open(F,"w",encoding="utf8").write(text);print("ok")
