"""🚦 Ends with 0 when another session holds or waits for a hub place with a command that names norm and still runs, else with 1. Usage: norm-runs.py"""
import glob,json,os,sys
for f in glob.glob(os.path.expanduser('~/.local/share/semio/hub-slots/slot-*'))+glob.glob(os.path.expanduser('~/.local/share/semio/hub-slots/queue/*')):
    try:e=json.load(open(f));os.kill(int(e['pid']),0)
    except (OSError,ValueError,KeyError): continue
    if e.get('session')!='worker-readiness' and 'norm' in str(e.get('command')): sys.exit(0)
sys.exit(1)
