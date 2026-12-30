"""⚖️ Compare normalized conflict states without selecting or applying a winner."""
import re

FIELDS = ('working','staged','heldQueue','observedSnapshot')
SHA = re.compile(r'[a-f0-9]{64}\Z')
MAX_SAFE = 9007199254740991

def state(value):
    """🧩 Validate one normalized state and return its explicit kind."""
    if value is None: return 'null'
    if type(value) is not dict or type(value.get('operation')) is not str: raise ValueError('state shape')
    operation = value['operation']
    if operation == 'delete' and set(value) == {'operation'}: return 'delete'
    if operation == 'link' and set(value) == {'operation','target'} and type(value['target']) is str: return 'link'
    if operation == 'put' and set(value) == {'operation','sha256','bytes','executable'}:
        sha, size, executable = value['sha256'], value['bytes'], value['executable']
        if type(sha) is str and SHA.fullmatch(sha) and type(size) is int and 0 <= size <= MAX_SAFE and type(executable) is bool: return 'put'
    raise ValueError('invalid normalized state')

def classify(row):
    """🔎 Return exact pair comparisons while treating snapshot evidence as historical."""
    if type(row) is not dict or set(row) != set(FIELDS): raise ValueError('row shape')
    kinds = {name:state(row[name]) for name in FIELDS}; comparisons = []
    for index,left in enumerate(FIELDS):
        for right in FIELDS[index+1:]:
            a,b = row[left],row[right]
            result = 'both-null' if a is None and b is None else 'same' if a is not None and b is not None and a == b else 'different'
            comparisons.append({'left':left,'right':right,'result':result})
    return {'kinds':kinds,'comparisons':comparisons,'snapshotObservation':'historical-unverified','defer':True}

def classify_rows(rows):
    """🗂️ Preserve every supplied path or refuse the entire input on an invalid row."""
    if type(rows) is not dict: raise ValueError('path map required')
    result = {}
    for path,row in rows.items():
        if type(path) is not str or not path: raise ValueError('nonempty path required')
        try: result[path] = classify(row)
        except ValueError as error: raise ValueError(f'{path!r}: {error}') from error
    return result
