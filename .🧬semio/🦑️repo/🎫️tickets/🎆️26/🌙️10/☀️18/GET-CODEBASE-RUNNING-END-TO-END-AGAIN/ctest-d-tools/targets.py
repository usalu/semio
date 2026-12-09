import json,sys,subprocess,os
os.chdir("/Users/ueli/Documents/semio")
names="@semio-tech/framework @semio-tech/framework-server @semio-tech/ui-react @semio-tech/ui-styling @semio-tech/assets @semio-tech/ui-styling-tokens @semio-tech/framework-rs @semio-tech/ui-contract-rs @semio-tech/ui-rs @semio-tech/framework-actor-rs @semio-tech/process @semio-tech/pets @semio-tech/pets-react @semio-tech/course @semio-tech/course-react @semio-tech/course-rs @semio-tech/pets-rs @teaching/proctor @teaching/architecture-course".split()
out=subprocess.run(["rg","--files","-g","📋️project.json","-g","!node_modules","-g","!.cache","-g","!.🧬semio","."],capture_output=True,text=True).stdout.split("\n")
for f in out:
    if not f: continue
    try: d=json.load(open(f))
    except Exception: continue
    if d.get("name") in names: print(d["name"],"|",f,"|"," ".join(sorted(d.get("targets",{}))))
