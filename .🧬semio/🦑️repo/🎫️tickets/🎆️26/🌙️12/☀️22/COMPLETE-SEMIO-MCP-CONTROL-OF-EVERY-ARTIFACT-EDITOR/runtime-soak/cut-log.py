"""Writes the first N records of a folder event log: cut-log.py <events.semio> <records> <out folder> (out gets .semio/events.semio)."""
import os,struct,sys
d=open(sys.argv[1],'rb').read(); at=0
for _ in range(int(sys.argv[2])): at+=24+struct.unpack_from('<Q',d,at+8)[0]
os.makedirs(sys.argv[3]+'/.semio',exist_ok=True); open(sys.argv[3]+'/.semio/events.semio','wb').write(d[:at])
