import getpass, os, subprocess, json
root=os.path.expanduser('~/.cache/semio/native-fallback')
results={}
for name,cmd in [('open', ['lsof','-nP','-a','-u',getpass.getuser(),'-Fn']),('process', ['ps','-Aeww','-o','command='])]:
 try:
  result=subprocess.run(cmd,capture_output=True,text=True,timeout=15,check=False)
  rows=result.stdout.splitlines()
  results[name]={'exit':result.returncode,'prefix_matches':sum(root in row for row in rows),'truncated':False}
 except (OSError,subprocess.TimeoutExpired) as error: results[name]={'error':type(error).__name__}
st=os.statvfs(root)
results['disk_free_bytes']=st.f_bavail*st.f_frsize
print(json.dumps(results))
