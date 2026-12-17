from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from threading import Barrier
import json
import os
import tempfile

root=next(Path(".").glob("🧰*/🛍*/🦑*/🔨*/🎫*tickets/🧪*/🧫*"))
fixture=json.loads((root/"listing-index-publication.json").read_text())
with tempfile.TemporaryDirectory(dir=Path(__file__).parent/"🗑️generated",prefix="io-") as directory:
    path=Path(directory)
    committed=path/Path(fixture["cache"]).name
    first=fixture["committed"]
    second=fixture["replacement"]
    committed.write_text(first)
    try:
        os.replace(path/"absent-stage",committed)
    except FileNotFoundError:
        pass
    else:
        raise AssertionError(fixture["failure"])
    assert committed.read_text()==first
    barrier=Barrier(2)
    def publish(row):
        number, value=row
        stage=path/f"stage-{number}"
        with stage.open("x") as stream:
            stream.write(value)
        barrier.wait()
        os.replace(stage,committed)
    with ThreadPoolExecutor(max_workers=2) as writers:
        list(writers.map(publish,enumerate((first,second))))
    assert committed.read_text() in (first,second)
    assert list(path.iterdir())==[committed]
    print("Python replaced independent stages; failed publication retained committed bytes.")
