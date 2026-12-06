"""Copies the tree files of the given stages (in order) over the TG4 overlay as real copies. Writes only below the overlay."""
import os,shutil,sys
OV=os.path.realpath("/Users/ueli/.l-H403/o/3f08/TG4")
assert OV.startswith("/Users/ueli/.l-H403/o/")
for stage in sys.argv[1:]:
    tree=os.path.join(stage,"tree")
    for d,_,fs in os.walk(tree):
        for f in fs:
            rel=os.path.relpath(os.path.join(d,f),tree)
            dst=os.path.join(OV,rel);os.makedirs(os.path.dirname(dst),exist_ok=True)
            assert os.path.realpath(os.path.dirname(dst)).startswith(OV+"/"),dst
            if os.path.lexists(dst):os.unlink(dst)
            shutil.copyfile(os.path.join(d,f),dst)
    print("layered",stage)
