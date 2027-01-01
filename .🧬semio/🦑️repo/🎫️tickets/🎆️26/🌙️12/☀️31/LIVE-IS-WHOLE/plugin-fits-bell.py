"""🔔 Rings when the two plugin traits on live hold everybody's functions once and both new files of g1-m01 are there, or after the given hours. Reads six files. Usage, from the checkout root: python3 -I plugin-fits-bell.py <hours>"""
import os,sys,time
R="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";T=[R+"📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs",R+"📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs"];N=[R+"📜️declaration/🧩️app/🧾️child-receipt/🦀️.rs",R+"🧵️retained-command/🔄️full-operation/🧾️child-receipt/🦀️.rs"]
def state():
    s=[open(p,encoding="utf8").read() for p in T]
    return [f"{f} {[t.count('fn '+f) for t in s]}" for f in("mounted_child_receipt_enabled","command_live_parent_requirement","media_export_link") if [t.count("fn "+f) for t in s]!=[1,1]]+["missing "+p[-44:] for p in N if not os.path.isfile(p)]
end=time.time()+float(sys.argv[1])*3600;old=None
while time.time()<end:
    now=state()
    if now!=old:print(time.strftime("%T"),now or "FITS",flush=True);old=now
    if not now:sys.exit()
    time.sleep(60)
