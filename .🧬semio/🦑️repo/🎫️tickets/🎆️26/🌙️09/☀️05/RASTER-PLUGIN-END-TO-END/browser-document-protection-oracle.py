"""Checks the neutral Store protection cases using independent SQLite transactions."""
import json
from pathlib import Path
import sqlite3
import tempfile

root = Path(__file__).resolve().parents[7]
cases = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/protected-document.json'
generated = Path(__file__).with_name('🗑️generated')


def result(case, database):
    if not case['locks']:
        return 'unavailable'
    owner = sqlite3.connect(database, timeout=0)
    contender = sqlite3.connect(database, timeout=0)
    try:
        if case['writer']:
            owner.execute('BEGIN IMMEDIATE')
        try:
            contender.execute('BEGIN IMMEDIATE')
        except sqlite3.OperationalError as error:
            assert error.sqlite_errorcode == sqlite3.SQLITE_BUSY
            return 'busy'
        try:
            owner.execute('BEGIN IMMEDIATE')
        except sqlite3.OperationalError as error:
            assert error.sqlite_errorcode == sqlite3.SQLITE_BUSY
        else:
            raise AssertionError('writer entered protected operation')
        if case['task'] == 'throw':
            contender.rollback()
            outcome = 'failed'
        else:
            contender.commit()
            outcome = 'complete'
        owner.execute('BEGIN IMMEDIATE')
        return outcome
    finally:
        contender.close()
        owner.close()


with tempfile.TemporaryDirectory(dir=generated) as directory:
    database = Path(directory) / 'protection.sqlite'
    current = json.loads(cases.read_text())['cases']
    for case in current:
        assert result(case, database) == case['result'], case['id']
print(f'{len(current)} neutral protection cases matched SQLite')
