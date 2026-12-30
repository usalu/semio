"""🚧 Decide whether supplied held-recovery facts permit staging, never applying."""
import re
import unicodedata

FIELDS = {'path','event','winner','working','expectedPreimage','observedCut','expectedCut','observedOwner','expectedOwner','holdIntent','pathPolicy','observedPermissions','expectedPermissions'}
SHA = re.compile(r'[a-f0-9]{64}\Z')
HLC = re.compile(r'[0-9]{13}-[0-9]{6}-[a-z0-9][a-z0-9-]{0,39}\Z')
TOKEN = re.compile(r'[A-Za-z0-9._:-]{1,128}\Z')
RESERVED = {'con','prn','aux','nul',*(f'com{i}' for i in range(1,10)),*(f'lpt{i}' for i in range(1,10))}

def canonical(path):
    """🧭 Reject nonportable or ambiguous relative path spellings."""
    if type(path) is not str or not path or unicodedata.normalize('NFC',path) != path: return False
    try:
        if len(path.encode('utf-16-le'))//2 > 256: return False
    except UnicodeEncodeError: return False
    parts = path.split('/')
    if any(not p or p in ('.','..') or len(p.encode('utf-8')) > 255 or p.endswith(('.', ' ')) or p.split('.')[0].casefold() in RESERVED for p in parts): return False
    return not any(unicodedata.category(ch) == 'Cc' or ch in '\\:*?"<>|' for ch in path)

def normalized(value, allow_null):
    """🧩 Validate an exact state; a filesystem preimage cannot be a tombstone."""
    if value is None: return allow_null
    if type(value) is not dict: return False
    kind = value.get('operation')
    if kind == 'delete': return not allow_null and set(value) == {'operation'}
    if kind == 'link': return set(value) == {'operation','target'} and type(value['target']) is str
    if kind == 'put' and set(value) == {'operation','sha256','bytes','executable'}:
        return type(value['sha256']) is str and SHA.fullmatch(value['sha256']) is not None and type(value['bytes']) is int and 0 <= value['bytes'] <= 9007199254740991 and type(value['executable']) is bool
    return False

def permissions(value):
    """🔑 Require closed permission facts without deriving authority from them."""
    return type(value) is dict and set(value) == {'stage','replace'} and all(type(value[key]) is bool for key in ('stage','replace'))

def decide(request, protected_paths, expected_protected_count):
    """⚖️ Compare supplied facts and return a non-authorizing staging decision."""
    no = lambda reason:{'decision':'defer','reason':reason}
    if type(request) is not dict or set(request) != FIELDS: return no('invalid-facts')
    event,winner = request['event'],request['winner']
    if type(event) is not dict or set(event) != {'hlc','state'} or type(winner) is not dict or set(winner) != {'path','hlc','state'}: return no('invalid-facts')
    if type(winner['path']) is not str or not 1 <= len(winner['path']) <= 256: return no('invalid-facts')
    if not all(type(value) is str and HLC.fullmatch(value) for value in (event['hlc'],winner['hlc'])) or not normalized(event['state'],False) or not normalized(winner['state'],False): return no('invalid-facts')
    if not normalized(request['working'],True) or not normalized(request['expectedPreimage'],True): return no('invalid-facts')
    if not all(type(request[key]) is str and SHA.fullmatch(request[key]) for key in ('observedCut','expectedCut')) or not all(type(request[key]) is str and TOKEN.fullmatch(request[key]) for key in ('observedOwner','expectedOwner')): return no('invalid-facts')
    if request['holdIntent'] not in ('active','inactive','unknown') or request['pathPolicy'] not in ('shared','private','unknown') or not permissions(request['observedPermissions']) or not permissions(request['expectedPermissions']): return no('invalid-facts')
    path = request['path']
    if not canonical(path): return no('noncanonical-path')
    if any(part.casefold() in ('.git','.cache','.claude') for part in path.split('/')) or request['pathPolicy'] != 'shared': return no('private-path')
    if type(expected_protected_count) is not int or not 0 <= expected_protected_count <= 100000 or type(protected_paths) not in (list,tuple) or len(protected_paths) != expected_protected_count or any(not canonical(item) for item in protected_paths): return no('invalid-protected-paths')
    if len({item.casefold() for item in protected_paths}) != len(protected_paths): return no('invalid-protected-paths')
    candidate = path.casefold()
    if any(candidate == item.casefold() or candidate.startswith(item.casefold()+'/') or item.casefold().startswith(candidate+'/') for item in protected_paths): return no('protected-path')
    if request['holdIntent'] != 'active': return no('hold-not-active')
    if request['observedOwner'] != request['expectedOwner']: return no('owner-mismatch')
    if request['observedCut'] != request['expectedCut']: return no('cut-mismatch')
    if winner['path'] != path or winner['hlc'] != event['hlc'] or winner['state'] != event['state']: return no('winner-mismatch')
    if request['working'] != request['expectedPreimage']: return no('preimage-mismatch')
    if request['observedPermissions'] != request['expectedPermissions'] or request['observedPermissions'] != {'stage':True,'replace':True}: return no('permission-mismatch')
    return {'decision':'stage-only','reason':'facts-match'}
