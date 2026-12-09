import os,shutil,subprocess,sys

def put(src,dst):
    os.makedirs(os.path.dirname(dst),exist_ok=True)
    if os.path.lexists(dst):os.remove(dst)
    flags={"darwin":["-c"],"linux":["--reflink=auto"]}.get(sys.platform)
    if flags is not None and subprocess.run(["cp",*flags,src,dst],capture_output=True).returncode==0:return
    shutil.copyfile(src,dst)
