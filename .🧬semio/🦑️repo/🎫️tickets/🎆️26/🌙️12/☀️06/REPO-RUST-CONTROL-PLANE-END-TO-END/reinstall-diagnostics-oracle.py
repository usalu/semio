from pathlib import Path
import json
import sqlite3

scope = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/")
fixtures = scope / '🔁️reinstall/📜️diagnostics/🧪️tests/🔣️.json'
vectors = json.loads(fixtures.read_bytes())
with sqlite3.connect(':memory:') as oracle:
    for row in vectors:
        data = ''.join(row['writes']).encode('utf-8')
        prior = row['start'] if row['start'] is not None else row['older']
        result = oracle.execute("""
            with stream(body, limit_bytes, prior) as (values (?, ?, ?)),
            extent(body, cut, limit_bytes, prior) as (
                select body, max(length(body)-1, 0) / limit_bytes * limit_bytes, limit_bytes, prior from stream
            )
            select substr(body, cut+1),
                case when cut=0 then prior else substr(body, cut-limit_bytes+1, limit_bytes) end
            from extent
        """, (data, row['maximum'], prior.encode('utf-8') if prior is not None else None)).fetchone()
        wanted = tuple(row[key].encode('utf-8') if row[key] is not None else None for key in ('active', 'previous'))
        assert result == wanted, (row['name'], result, wanted)
        assert all(segment is None or len(segment) <= row['maximum'] for segment in result)
policy = json.loads((scope / '🧬️schema/🔁️reinstall.json').read_bytes())
assert policy['maximumLogBytes'] == 4 * 1024 ** 2 and policy['outputKeptBytes'] == 256 * 1024
assert policy['logFile'] != 'reinstall.log' and policy['previousLogFile'] != 'reinstall.log'
data = (scope / '🔁️reinstall/🦀️.rs').read_text()
assert '.append(true)' not in data and '.stdout(Stdio::piped()).stderr(Stdio::piped())' in data
assert data.index('let outcome = flight::single_flight') < data.index('diagnostics::Log::open') < data.index('let outcome = install_with_recapture')
assert 'writer.take()' in data
paths = [scope / '🧬️schema/🔁️reinstall.json', scope / '🔁️reinstall/🦀️.rs', *fixtures.parent.parent.rglob('*')]
for path in paths:
    if path.is_file():
        assert len(str(path.resolve())) < 256 and all(line.rstrip() == line for line in path.read_text().splitlines())
print(f'{len(vectors)} SQLite byte-retention cases passed; flight ownership, stream routing, names and path budgets checked')
