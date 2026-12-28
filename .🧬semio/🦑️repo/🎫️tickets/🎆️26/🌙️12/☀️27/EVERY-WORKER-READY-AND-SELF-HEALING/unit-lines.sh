python3 - <<'P'
import glob,json,os,time
for h in glob.glob(os.path.expanduser("~/.cache/semio/cas/v1/h/unit-cache-*.json")):
    r=json.load(open(h)).get("root") or ""
    for f in glob.glob(r+"/x/*.jsonl")+glob.glob(r+"/y/lookups*.jsonl"):
        for l in open(f,errors="replace"):
            if "semio_os_mcp_plugin_runtime" in l:
                j=json.loads(l);print(time.strftime("%d. %H:%M:%S",time.localtime(j.get("atMs",0)/1000)),f[-22:],j.get("kind"),(j.get("key") or "")[:16],j.get("milliseconds"),j.get("peakRssBytes"),j.get("reason"))
P
