#!/usr/bin/env python3
"""📥️ Places the newest published bytes of absent files that share a path part, new files only and hash checked: python3 apply-group.py <path part>. For a small coherent group that live already mounts while the replica still queues it."""
import hashlib, os, pickle, sys
os.chdir('/Users/ueli/Documents/semio'); G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated/live-tree'
entries = pickle.load(open(f'{G}/journal.pickle', 'rb'))['entries']
for p in sorted(entries, key=lambda p: ('/🧪️tests/' not in p, p)):
    if sys.argv[1] not in p or os.path.exists(p): continue
    h, operation, digest, _ = max(entries[p])
    if operation != 'put': continue
    data = open(f'/Volumes/semio-store/v1/blobs/{digest[:2]}/{digest}', 'rb').read()
    assert hashlib.sha256(data).hexdigest() == digest, p
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, 'xb') as f: f.write(data)
    print('placed', h.split('-', 2)[2], len(data), p[-110:])
