"""📮️ Brings what has changed on the workbench into the ticket folder, gathered, at most once an hour (rule of 1 January, 12:08). to-the-ticket.py [--look]"""
import filecmp,os,shutil,sys,time
W=os.path.dirname(os.path.abspath(__file__));T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE";M=W+"/🗑️generated/last-gathered"
new=[f for f in sorted(os.listdir(W)) if os.path.isfile(W+"/"+f) and not f.startswith("._") and not (os.path.isfile(T+"/"+f) and filecmp.cmp(W+"/"+f,T+"/"+f,False))]
print(len(new),"changed:",", ".join(new))
if "--look" in sys.argv or not new:sys.exit()
if os.path.exists(M) and time.time()-os.path.getmtime(M)<3600:sys.exit("NOT YET: the last gathering is less than an hour ago")
late=[f for f in new if os.path.isfile(T+"/"+f) and os.path.getmtime(T+"/"+f)>os.path.getmtime(W+"/"+f)]
for f in new:
    if f not in late:shutil.copyfile(W+"/"+f,T+"/"+f)
open(M,"w").close();print("gathered",len(new)-len(late),"| newer in the ticket, left:",late)
