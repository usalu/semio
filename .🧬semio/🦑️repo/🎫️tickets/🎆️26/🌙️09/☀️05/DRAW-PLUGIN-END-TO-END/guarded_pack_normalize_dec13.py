"""🧩 Validate guarded payload metadata without issuing source authority."""
from hashlib import sha256
import re
import unicodedata
from typing import Protocol

MAX_ENTRIES=512
MAX_BYTES=33554432
MAX_PATH=256
REFUSED={'.git','node_modules','.cache','target'}
RESERVED={*(f'COM{i}' for i in range(1,10)),*(f'LPT{i}' for i in range(1,10)),'CON','PRN','AUX','NUL'}

class PayloadSource(Protocol):
    def entries(self)->list[str]: ...
    def read(self,path:str)->tuple[bytes,bool]: ...

def path_key(path):
    if not isinstance(path,str) or not path or len(path.encode('utf-16-le'))//2>MAX_PATH:
        raise ValueError('invalid path length')
    segments=path.split('/')
    if any(not part or part in {'.','..'} or part in REFUSED or part[-1] in ' .' or
           part.split('.')[0].upper() in RESERVED or any(ord(c)<32 or c in '\\:<>"|?*' for c in part)
           for part in segments):
        raise ValueError('nonportable path')
    return path.encode('utf-16-be')

def normalize(proposal,source:PayloadSource):
    if proposal.get('version')!=1 or not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9._-]{0,63}',proposal.get('id','')):
        raise ValueError('invalid stage identity')
    lane,title=proposal.get('lane'),proposal.get('title')
    if not isinstance(lane,str) or not 1<=len(lane)<=64 or not isinstance(title,str) or len(title)>200:
        raise ValueError('invalid stage label')
    bases,outputs=proposal.get('bases'),proposal.get('outputs')
    if not isinstance(bases,dict) or not isinstance(outputs,dict) or set(bases)!=set(outputs) or len(bases)>MAX_ENTRIES:
        raise ValueError('stage roster mismatch')
    paths=sorted(bases,key=path_key)
    folded=[unicodedata.normalize('NFC',path).casefold() for path in paths]
    if len(set(folded))!=len(folded):raise ValueError('portable path collision')
    entries=source.entries()
    if len(entries)!=len(set(entries)) or set(entries)!=set(paths): raise ValueError('payload roster mismatch')
    rows=[]; total=0
    for path in paths:
        base,after=bases[path],outputs[path]
        if (base is not None and (not isinstance(base,str) or not re.fullmatch(r'[0-9a-f]{64}',base))) or not isinstance(after,str) or not re.fullmatch(r'[0-9a-f]{64}',after):
            raise ValueError('invalid digest')
        payload,executable=source.read(path)
        if not isinstance(payload,bytes) or type(executable) is not bool: raise ValueError('invalid payload')
        total+=len(payload)
        if total>MAX_BYTES or sha256(payload).hexdigest()!=after: raise ValueError('payload digest or budget')
        rows.append({'path':path,'base':base,'after':after,'bytes':len(payload),'executable':executable,'changed':base!=after})
    official={'version':1,'id':proposal['id'],'lane':lane,'title':title,'bases':{p:bases[p] for p in paths},'deletes':[]}
    return official,rows
