import json,os,subprocess,sys
d=json.load(open(os.path.expanduser("~/.local/share/semio/stuck-files-rivals-2026-12-28/index.json")))
F="~/.local/share/semio/stuck-files-rivals-2026-12-28/"
for m in sys.argv[1:]:
  mine=[(r["path"],v["sha256"]) for r in d for v in r["versions"] if "g1-"+m in v["machines"] and not v["decided"]]
  L="\n".join(f"- {p} ({s[:8]})" for p,s in mine)
  en=f"Another version of these new files is now shared by everyone; yours was never published and is replaced when it arrives:\n{L}\nNothing is lost: your version is saved on the hub (g1-server) in {F}, under its full checksum. If yours had something the shared one lacks, edit the shared file."
  de=f"Von diesen neuen Dateien gilt jetzt für alle eine andere Fassung; deine wurde nie veröffentlicht und wird beim Eintreffen ersetzt:\n{L}\nNichts geht verloren: Deine Fassung liegt auf dem Hub (g1-server) in {F}, unter ihrer vollständigen Prüfsumme. Fehlt der gemeinsamen Datei etwas aus deiner, ergänze es dort."
  r=subprocess.run([os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/fleet-agents.ts","send","--to=g1-"+m,"--notice=06c0ce1cace7a0d9","--en="+en,"--de="+de],capture_output=True,text=True,timeout=80,env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_REPO_SELF_REINSTALL":"off"})
  print(m,len(mine),"files, exit",r.returncode,(r.stdout+r.stderr).strip()[-350:],flush=True)
