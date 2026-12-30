"""🌃️ At night (01:00 to 05:00) the full listings of the sending machines, one after the other: full-listing.py --gentle, then on the hub three-counts.py, then copy-named.py for what no size explains. A machine that is not calm is left and tried again after the others. By the main session's word of 30 December for m18, m21, m15, m03, m10 and m12 (there also what its sync set aside; its sync stays off); none of the danger list; with --day m02, m06, m11 and m17, by the word of 13:20. m08 never: its reset is unfinished. Usage: python3 -I night-listings.py <m18> …"""
import os,subprocess,sys,time
C=os.path.dirname(os.path.abspath(__file__));os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false",SEMIO_REPO_SELF_REINSTALL="off");R="/Users/ueli/Documents/semio";DAY="--day" in sys.argv;left=[m for m in sys.argv[1:] if m[0]!="-"];ALLOWED={"m02","m06","m11","m17"} if DAY else {"m18","m21","m15","m03","m10","m12"};assert set(left)<=ALLOWED,"not allowed"
say=lambda *a:print(time.strftime("%d %H:%M"),*a,flush=True);night=lambda:DAY or 1<=time.localtime().tm_hour<5;run=lambda *a:subprocess.run(["nice","-n","15",*a],cwd=R).returncode
while not night():time.sleep(60)
while left and night():
    m=left.pop(0);c=run(sys.executable,"-B","-I",C+"/full-listing.py",m,"3","--gentle",*(["--day"] if DAY else []));say(m,"listing ended with",c)
    if c==5:break
    if c:left.append(m);time.sleep(600 if len(left)<2 else 60);continue
    if run("repo","capacity","run","--memory=900","--",sys.executable,"-I",C+"/three-counts.py",m)==0:say(m,"saved, exit",run(sys.executable,"-B","-I",C+"/copy-named.py",m,"200"),*(["lost, exit",run(sys.executable,"-B","-I",C+"/save-lost.py",m)] if m=="m12" else []))
say("end; not done:",left)
