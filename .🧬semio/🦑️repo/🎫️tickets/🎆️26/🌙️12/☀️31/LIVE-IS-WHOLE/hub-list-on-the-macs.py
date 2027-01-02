"""🔭️ Which hub list and lock the eight running Macs have, by size against the known texts, and whether the four old eurocode folders lie there. Reads only. Usage, from the checkout root: python3 -I hub-list-on-the-macs.py"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import glob,json,os,subprocess,time
B="/Users/Shared/semio-store/v1/blobs/";z=lambda h:os.path.getsize(glob.glob(B+h[:2]+"/"+h+"*")[0]);L={z("f2855a86"):"good",z("f255b35a"):"OLD"};K={os.path.getsize("🌎️hub/Cargo.lock"):"live",z("f8f030f1"):"f8f030f1"};K.setdefault(z("bf8c323d"),"bf8c323d");E="🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/🗃️apps"
print("live list",L.get(os.path.getsize("🌎️hub/Cargo.toml"),"ANOTHER"),time.strftime("%T"))
for m in("m01","m07","m10","m14","m15","m16","m18","m21"):
    try:
        r=json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":["🌎️hub",E]},ensure_ascii=False)],capture_output=True,text=True,timeout=40).stdout)["result"]["rows"];e={x[0]:x for x in r[0]["entries"]};t=lambda n:time.strftime("%H:%M:%S",time.localtime(e[n][3]/1000))
        print(m,"list",L.get(e["Cargo.toml"][2],"OWN %d"%e["Cargo.toml"][2]),t("Cargo.toml"),"| lock",K.get(e["Cargo.lock"][2],"OWN %d"%e["Cargo.lock"][2]),t("Cargo.lock"),"| old folders",sum("en1997" in x[0] or "en1998" in x[0] for x in r[1].get("entries",[])))
    except Exception as x:print(m,"no answer",type(x).__name__)
