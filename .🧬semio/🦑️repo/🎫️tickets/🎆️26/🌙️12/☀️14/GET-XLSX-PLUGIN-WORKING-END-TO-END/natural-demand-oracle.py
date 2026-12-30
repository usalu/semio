import json
from pathlib import Path
from pydantic import BaseModel, model_validator

class Law(BaseModel):
    sourceCapacity: int
    demandCapacity: int
    shortCapacity: int
    impossibleCapacity: int

    @model_validator(mode='after')
    def ordering(self):
        assert 0 < self.shortCapacity < self.demandCapacity <= self.sourceCapacity < self.impossibleCapacity
        return self

fixture = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🧫️fixtures/🚰️streamed-decode/demand.json')
law = Law.model_validate(json.loads(fixture.read_text()))
assert [('yield' if current < law.demandCapacity else 'run') for current in (law.shortCapacity, law.sourceCapacity)] == ['yield','run']
assert law.impossibleCapacity > law.sourceCapacity
print('pydantic demand fixture and independent capacity comparison: pass')
