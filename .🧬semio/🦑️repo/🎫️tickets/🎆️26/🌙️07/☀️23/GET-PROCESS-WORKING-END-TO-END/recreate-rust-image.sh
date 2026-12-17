#!/bin/zsh
# ♻️ One-time rebuild of the rust cache image at ${1:-32768} MiB: creates a ${SEED:-2048} MiB image (seeded with the user-owned silence markers so macOS never creates `.fseventsd` as root; create preallocates, adds an EFI partition above about 2 GiB and caps growth near 17.6 GiB; stepwise resizes before the copy stay sparse), copies the live content (one filesystem, hard links kept) into a freshly created image so the host only holds the bytes in use, swaps it in at the canonical mount point, reattaches the nested sealed shard and rewrites the receipt for the new file. Pauses the build drivers given as further arguments and ends every holder of the image.
R=${0:A:h:h:h:h:h:h:h:h}; I=$R/.cache/b/r; M=$I/m; S=$M/u/sealed; N=$I/n; MIB=${1:-32768}; shift
drivers=($@)
(( ${#drivers} )) && kill -STOP $drivers
resume() { mount | grep -q " on $M " && ! mount | grep -q " on $S " && { [[ -f $I/s/sealed/fixed.dmg ]] && diskutil image attach --nobrowse --mountOptions owners --mountPoint $S $I/s/sealed/fixed.dmg } >/dev/null; rm -f $M/u/fl/uploader.stop; (( ${#drivers} )) && kill -CONT $drivers }
holders() { lsof -t +D $M 2>/dev/null | sort -u }
mkdir -p $M/u/fl && date +%s > $M/u/fl/uploader.stop
nested() { mount | awk -v m="$M/" 'index($3,m)==1{print $3}' | grep -v "^$S\$" | sort -r }
for n in $(nested); do h=($(lsof -t +D $n 2>/dev/null | sort -u)); (( ${#h} )) && kill $h 2>/dev/null; sleep 1; hdiutil detach $n >/dev/null 2>&1 || hdiutil detach -force $n >/dev/null 2>&1; done
for i in {1..20}; do
  h=($(holders)); (( ${#h} )) && { kill $h 2>/dev/null; sleep 2; h=($(holders)); (( ${#h} )) && kill -9 $h 2>/dev/null; }
  mount | grep -q " on $S " || break
  hdiutil detach $S >/dev/null 2>&1 && break
  sleep 1
done
mount | grep -q " on $S " && { echo "sealed detach failed"; resume; exit 1; }
rm -f $I/new.dmg; mkdir -p $N
seed=$(mktemp -d); mkdir -p $seed/.fseventsd; touch $seed/.fseventsd/no_log $seed/.metadata_never_index
hdiutil create -size ${SEED:-2048}m -format UDRW -nospotlight -fs APFS -volname semio -srcfolder $seed $I/new.dmg >/dev/null; rc=$?; rm -rf $seed; (( rc == 0 )) || { echo "create failed"; resume; exit 1; }
for step in 16384 24576 $MIB; do (( step <= MIB )) && { hdiutil resize -size ${step}m $I/new.dmg || { echo "resize to $step failed"; rm -f $I/new.dmg; resume; exit 1; } }; done
du -h $I/new.dmg
diskutil image attach --nobrowse --mountOptions owners --mountPoint $N $I/new.dmg >/dev/null || { echo "attach new failed"; rm -f $I/new.dmg; resume; exit 1; }
rsync -aHx --numeric-ids --exclude=/.fseventsd --exclude=/.metadata_never_index --exclude=/.Spotlight-V100 --exclude=/.Trashes --exclude=/.DocumentRevisions-V100 $M/ $N/ 2>$I/rsync.err; rc=$?; (( rc == 23 || rc == 24 )) && ! grep -v 'open (2)\|vanished\|some files' $I/rsync.err | grep -q . && rc=0
mkdir -p $N/u/sealed; rm -f $N/u/fl/uploader.stop
(( rc == 0 )) || { echo "copy failed rc=$rc"; hdiutil detach $N; rm -f $I/new.dmg; resume; exit 1; }
hdiutil detach $N >/dev/null
for i in {1..20}; do
  h=($(holders)); (( ${#h} )) && kill -9 $h 2>/dev/null
  hdiutil detach $M >/dev/null 2>&1 && break
  sleep 1
done
mount | grep -q " on $M " && { echo "detach failed"; rm -f $I/new.dmg; resume; exit 1; }
mv $I/fixed.dmg $I/old.dmg && mv $I/new.dmg $I/fixed.dmg
diskutil image attach --nobrowse --mountOptions owners --mountPoint $M $I/fixed.dmg >/dev/null || { echo "attach failed, restoring"; mv $I/fixed.dmg $I/new.dmg; mv $I/old.dmg $I/fixed.dmg; diskutil image attach --nobrowse --mountOptions owners --mountPoint $M $I/fixed.dmg >/dev/null; { [[ -f $I/s/sealed/fixed.dmg ]] && diskutil image attach --nobrowse --mountOptions owners --mountPoint $S $I/s/sealed/fixed.dmg } >/dev/null; resume; exit 1; }
{ [[ -f $I/s/sealed/fixed.dmg ]] && diskutil image attach --nobrowse --mountOptions owners --mountPoint $S $I/s/sealed/fixed.dmg } >/dev/null
python3 -I - $I/image.json $I/fixed.dmg $MIB <<'EOF'
import json,os,sys;p,f,m=sys.argv[1],sys.argv[2],int(sys.argv[3]);r=json.load(open(p));st=os.stat(f);fs=m*1048576
r.update(dev=st.st_dev,ino=st.st_ino,size=st.st_size,filesystemBytes=fs,maximumPhysicalBytes=fs+1048576);open(p+".tmp","w").write(json.dumps(r,separators=(",",":")))
os.replace(p+".tmp",p)
EOF
rm -f $I/old.dmg; rmdir $N 2>/dev/null
resume
df -h $M | tail -1; du -h $I/fixed.dmg; df -h /System/Volumes/Data | tail -1
