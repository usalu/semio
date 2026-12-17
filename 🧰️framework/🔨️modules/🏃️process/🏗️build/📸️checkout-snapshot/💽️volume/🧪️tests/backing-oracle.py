"""🔎️ Independently classifies observed overlay facts with SQLite."""
import json
import re
import sqlite3
import sys


def image_ok(s):
    i = s['image']
    return i['regular'] and not i['symlink'] and i['links'] == '1'


def mount_ok(s):
    m = s['mount']
    return (m['directory'] and not m['symlink'] and m['marked'] and m['device'] != s['homeDevice']
            and m['nodeBlock'] and re.fullmatch(r'/dev/disk\d+(?:s\d+)*', m['node']) is not None
            and m['device'] == m['nodeDevice'])


def mapping(s):
    db = sqlite3.connect(':memory:')
    db.executescript('CREATE TABLE images (id INTEGER, path TEXT); CREATE TABLE mounts (id INTEGER, path TEXT); CREATE TABLE devices (id INTEGER, path TEXT);')
    for index, row in enumerate(s['rows']):
        db.execute('INSERT INTO images VALUES (?,?)', (index, row['image']))
        db.executemany('INSERT INTO mounts VALUES (?,?)', [(index, x) for x in row['mounts']])
        db.executemany('INSERT INTO devices VALUES (?,?)', [(index, x) for x in row['devices']])
    rows = db.execute('SELECT DISTINCT i.id FROM images i LEFT JOIN mounts m ON m.id=i.id WHERE i.path=? OR m.path=?', (s['image']['path'], s['mount']['path'])).fetchall()
    if len(rows) != 1:
        return None
    index = rows[0][0]
    row = s['rows'][index]
    devices, mounts = row['devices'], row['mounts']
    whole = re.match(r'^/dev/disk\d+', s['mount']['node'])[0]
    conflicts = db.execute('SELECT COUNT(*) FROM devices d JOIN devices x ON d.path=x.path AND d.id<>x.id WHERE d.id=?', (index,)).fetchone()[0]
    if (row['image'] != s['image']['path'] or mounts.count(s['mount']['path']) != 1 or not devices
            or any(re.fullmatch(r'/dev/disk\d+', x) is None for x in devices) or whole not in devices
            or len(set(devices)) != len(devices) or len(set(mounts)) != len(mounts) or conflicts):
        return None
    return (row['image'], sorted(devices), sorted(mounts))


def verdict(before, after):
    if not image_ok(before) or not image_ok(after):
        return 'image'
    if not mount_ok(before) or not mount_ok(after):
        return 'mount'
    first, last = mapping(before), mapping(after)
    if first is None or last is None:
        return 'mapping'
    if before['image'] != after['image'] or before['mount'] != after['mount'] or before['homeDevice'] != after['homeDevice'] or first != last:
        return 'changed'
    return 'verified'


print(json.dumps([verdict(row['before'], row['after']) for row in json.loads(sys.argv[1])]))
