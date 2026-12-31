import csv
import struct
from pathlib import Path

base = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures')
records = {fields[0]: fields for line in (base / 'resource-records.txt').read_text().splitlines() if (fields := line.split('|'))}
for case in csv.DictReader((base / 'resource-plan-turns.csv').read_text().splitlines()):
    fields = records[case['case']]
    source, limit = bytes.fromhex(fields[2]), int(fields[3])
    budget = int(case['budget'])
    offset = count = 0
    work = []
    status = 'ok'
    while True:
        used = 0
        try:
            while used < budget and offset < len(source):
                used += 1
                if count >= limit:
                    raise OverflowError()
                def take(n):
                    global offset
                    if n > len(source) - offset:
                        raise EOFError()
                    result = source[offset:offset+n]
                    offset += n
                    return result
                take(6)
                length = take(1)[0]
                take(length)
                take((length + 1) & 1)
                size = struct.unpack('>I', take(4))[0]
                take(size)
                take(min(size & 1, len(source) - offset))
                count += 1
        except OverflowError:
            status = 'limit'
        except EOFError:
            status = 'truncated'
        work.append(used)
        if status != 'ok' or offset == len(source):
            break
    assert ':'.join(map(str, work)) == case['work'], case
    assert status == case['status'], case
print('independent resource framing and bounded turn vectors passed')
