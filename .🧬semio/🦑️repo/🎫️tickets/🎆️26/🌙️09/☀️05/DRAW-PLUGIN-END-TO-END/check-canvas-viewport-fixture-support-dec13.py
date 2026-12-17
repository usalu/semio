"""🎞️ Run linked scene output viewport custody tests on the guarded source."""
from pathlib import Path
import sqlite3

ticket=Path(__file__).resolve().parent
runner=ticket/'check-canvas-frame-grouped-held-linked-dec13.py'

def definition(path, marker):
    source=path.read_text()
    start=source.index(marker)
    return source[source.rindex('#[derive(',0,start):source.index('}',start)+1]

def viewport_pieces(ticket,archive,member):
    pieces=(ticket/'check-canvas-frame-grouped-pieces-dec13.rs').read_text()
    start=pieces.index('mod actual_frame_output {')
    end=pieces.index('mod actual_frame_container {',start)
    exact=member(archive,'🎁️frame-output/🦀️.rs')
    theme=Path('🧰️framework/🔨️modules/🖱️ui/🎨️styling/🎭️theme')
    rect=definition(theme/'📐️geometry/🦀️.rs','pub struct Rect {')
    level=definition(theme/'🧩️component/🦀️.rs','pub enum Level {')
    return (pieces[:start]+'mod viewport_theme {pub mod geometry {\n'+rect+'\n}\n'+level+'\n}\n'
        +'mod actual_frame_output {\n'+exact+'\nuse crate::viewport_theme as semio_ui_theme;\n}\n'
        +pieces[end:]+(ticket/'check-canvas-viewport-handoff-dec13.rs').read_text())

def oracle(result):
    actual=[tuple(float(x) for x in line.split()[1:]) for line in result.splitlines()
        if line.startswith('Viewport-custody ')]
    with sqlite3.connect(':memory:') as sql:
        sql.executescript('''create table paint(id integer primary key,x real,y real,w real,h real,level integer,sealed integer);
            insert into paint values (1,-13.25,18.5,120,23,1,1),(2,67,0.5,120,23,2,1);''')
        expected=sql.execute('select x,y,w,h,level from paint where sealed=1 order by id').fetchall()
    assert actual==expected,(actual,expected)
    print('Frame viewport paint order matched SQLite',sqlite3.sqlite_version)

