"""📸 Compare explicitly pinned compact landing outcomes with an already-held root."""
import argparse
import hashlib
import json
import os
import re
import stat
import unicodedata
from pathlib import Path

HASH=re.compile(r'^[0-9a-f]{64}$')
def fail(message): raise ValueError(message)
def digest(data): return hashlib.sha256(data).hexdigest()
def unique_json(data):
    def pairs(items):
        value={}
        for key,item in items:
            if key in value: fail('duplicate JSON key')
            value[key]=item
        return value
    return json.loads(data,object_pairs_hook=pairs)
def hash_value(value,nullable=False):
    if nullable and value is None: return
    if not isinstance(value,str) or not HASH.fullmatch(value): fail('invalid SHA-256')
def logical(path):
    if not isinstance(path,str) or not path or path!=unicodedata.normalize('NFC',path): fail('invalid path')
    for part in path.split('/'):
        if not part or part in ('.','..') or part.casefold()=='.git' or re.search(r'[\\:\x00-\x1f\x7f]',part) or part.endswith((' ','.')): fail('invalid path')
    return path
def alias(path): return unicodedata.normalize('NFC',path).casefold()
def plain_path(path):
    path=Path(os.path.abspath(path)); current=Path(path.anchor)
    for part in path.parts[1:]:
        names=[name for name in os.listdir(current) if alias(name)==alias(part)]
        if len(names)!=1 or unicodedata.normalize('NFC',names[0])!=part: fail('path spelling differs or is aliased: '+str(current/part))
        current=current/part
        info=os.lstat(current)
        if stat.S_ISLNK(info.st_mode): fail('symlink in path: '+str(current))
    return path
def regular_file(path,collect=False):
    path=plain_path(path)
    if not stat.S_ISREG(os.lstat(path).st_mode): fail('regular file required: '+str(path))
    fd=os.open(path,os.O_RDONLY|getattr(os,'O_NOFOLLOW',0)|getattr(os,'O_NONBLOCK',0))
    try:
        before=os.fstat(fd)
        if not stat.S_ISREG(before.st_mode): fail('regular file required: '+str(path))
        if collect and before.st_size>64*1024*1024: fail('inventory exceeds size bound')
        chunks=[]; hasher=hashlib.sha256(); size=0
        while True:
            chunk=os.read(fd,65536)
            if not chunk: break
            hasher.update(chunk);size+=len(chunk)
            if collect: chunks.append(chunk)
        after=os.fstat(fd)
        if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns,before.st_ctime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns,after.st_ctime_ns): fail('file changed while reading')
        again=os.lstat(plain_path(path))
        if (again.st_dev,again.st_ino,again.st_size,again.st_mtime_ns,again.st_ctime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns,after.st_ctime_ns): fail('path changed while reading')
        if size!=after.st_size: fail('short read')
        return (hasher.hexdigest(),b''.join(chunks) if collect else None)
    finally: os.close(fd)
def absent(root,path):
    current=root
    for part in path.split('/'):
        names=os.listdir(current)
        aliases=[name for name in names if alias(name)==alias(part)]
        if aliases and (len(aliases)!=1 or unicodedata.normalize('NFC',aliases[0])!=part): fail('aliased deletion path')
        current=current/part
        try: info=os.lstat(current)
        except FileNotFoundError: return True
        if stat.S_ISLNK(info.st_mode): fail('symlink in deletion path')
    return False
def check(root,selection_path,selection_pin,descriptors):
    hash_value(selection_pin)
    root=plain_path(root)
    if not root.is_dir(): fail('root must be a directory')
    _,raw=regular_file(selection_path,True)
    if digest(raw)!=selection_pin: fail('selection pin mismatch')
    selection=unique_json(raw)
    if not isinstance(selection,dict) or set(selection) not in ({'version','stages','entries'},{'version','stages','entries','prerequisites'}) or selection['version']!=1: fail('invalid selection')
    stages=selection['stages']; selected=selection['entries']
    if not isinstance(stages,list) or not stages or not isinstance(selected,list) or not selected: fail('invalid selection lists')
    pins={}; stage_aliases=set()
    for row in stages:
        if not isinstance(row,dict) or set(row)!={'id','sha256'} or not isinstance(row['id'],str) or not row['id'] or row['id'] in pins: fail('invalid selected stage')
        if alias(row['id']) in stage_aliases: fail('aliased stage identity')
        stage_aliases.add(alias(row['id']));hash_value(row['sha256']);pins[row['id']]=row['sha256']
    expected={}; aliases=set()
    for row in selected:
        if not isinstance(row,dict) or set(row)!={'path','base','after'}: fail('invalid selection row')
        path=logical(row['path']);hash_value(row['base'],True);hash_value(row['after'],True)
        if alias(path) in aliases: fail('aliased selection path')
        aliases.add(alias(path));expected[path]=(row['base'],row['after'])
    prerequisites=selection.get('prerequisites',[])
    if not isinstance(prerequisites,list): fail('invalid prerequisites')
    prerequisite_paths={}
    for row in prerequisites:
        if not isinstance(row,dict) or set(row)!={'path','sha256'}: fail('invalid prerequisite')
        path=logical(row['path']);hash_value(row['sha256'])
        if alias(path) in aliases: fail('duplicate or aliased prerequisite path')
        aliases.add(alias(path));prerequisite_paths[path]=row['sha256']
    for path in aliases:
        parts=path.split('/')
        if any('/'.join(parts[:index]) in aliases for index in range(1,len(parts))): fail('file path is a parent of another selection')
    actual={}; actual_aliases=set(); ids=set(); object_count=0
    for descriptor_path in descriptors:
        descriptor_path=plain_path(descriptor_path); _,data=regular_file(descriptor_path,True); stage=unique_json(data)
        if not isinstance(stage,dict) or stage.get('version')!=1 or not isinstance(stage.get('id'),str): fail('invalid descriptor')
        name=stage['id']
        if name in ids or name not in pins or digest(data)!=pins[name]: fail('unexpected stage or descriptor pin mismatch')
        ids.add(name); bases=stage.get('bases'); objects=stage.get('objects'); deletes=stage.get('deletes')
        if not isinstance(bases,dict) or not isinstance(objects,dict) or not isinstance(deletes,list) or len(deletes)!=len(set(deletes)): fail('invalid stage inventory')
        if set(bases)!=set(objects)|set(deletes) or set(objects)&set(deletes): fail('missing or unexpected base selection')
        for path,base in bases.items():
            logical(path);hash_value(base,True);after=objects.get(path)
            if path in objects:
                hash_value(after); content_hash,_=regular_file(descriptor_path.parent/'objects'/after)
                if content_hash!=after: fail('stage object hash mismatch')
                object_count+=1
            key=alias(path)
            if key in actual_aliases: fail('duplicate or aliased stage path')
            actual_aliases.add(key);actual[path]=(base,after)
    if ids!=set(pins): fail('missing selected stage')
    if actual!=expected: fail('descriptor and independently pinned selection differ')
    for path,(_,after) in sorted(expected.items()):
        if after is None:
            if not absent(root,path): fail('deleted path exists: '+path)
        else:
            content_hash,_=regular_file(root.joinpath(*path.split('/')))
            if content_hash!=after: fail('snapshot content mismatch: '+path)
    for path,sha256 in sorted(prerequisite_paths.items()):
        content_hash,_=regular_file(root.joinpath(*path.split('/')))
        if content_hash!=sha256: fail('snapshot prerequisite mismatch: '+path)
    return {'version':1,'selectionSha256':selection_pin,'stages':len(ids),'writes':object_count,'deletes':len(expected)-object_count,'prerequisites':len(prerequisite_paths),'root':str(root)}

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root',required=True);parser.add_argument('--selection',required=True);parser.add_argument('--selection-sha256',required=True);parser.add_argument('--stage',action='append',required=True)
    args=parser.parse_args()
    print(json.dumps(check(args.root,args.selection,args.selection_sha256,args.stage),ensure_ascii=False,sort_keys=True))
