#!/usr/bin/env python3
"""📏️ Oracle of the file-budget case: the published roster of the component model, counted from the schema documents.

python-json-patch resolves one RFC 6901 pointer into each of the four schema documents the publisher reads —
the protocol of the model, the host-guest contract identity, the emitter binding and the actor preparation — and the
union of the files they name is the roster of a release; a prototype adds the emitter binding. The TypeScript runtime
reads the same documents through imports; nothing here shares code with it.

@see https://python-json-patch.readthedocs.io/
@see ../../🟦️.ts
"""

# region 🔖️Imports
import json
import pathlib

from jsonpatch import JsonPointer

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
PLUGIN = pathlib.Path(__file__).resolve().parents[4]
DOCUMENTS = {
    "model": PLUGIN / "📦️model" / "🧬️schema" / "🔣️.json",
    "contract": PLUGIN / "🖨️describe" / "🏷️component-receipt" / "🤝️host-guest-contract" / "🧬️schema" / "🔣️.json",
    "emitter": PLUGIN / "🖨️describe" / "🛠️emitter" / "🧬️schema" / "🔣️.json",
}
POINTERS = {
    "protocol": ("model", "/definitions/Protocol/const"),
    "image": ("model", "/definitions/ActorPreparation/const/image"),
    "receipt": ("model", "/definitions/ActorPreparation/const/receipt"),
    "record": ("contract", "/$defs/HostGuestContractIdentityV1/const/recordFile"),
    "binding": ("emitter", "/definitions/Protocol/const/pinBinding"),
}


def read(name):
    """📖️ One pointer of one published schema document."""
    document, pointer = POINTERS[name]
    return JsonPointer(pointer).resolve(json.loads(DOCUMENTS[document].read_text(encoding="utf-8")))


def roster(mode):
    """📏️ The files a publication of the mode writes, sorted by code point."""
    names = {*read("protocol").values(), read("record"), read("image"), read("receipt")}
    if mode == "prototype":
        names.add(read("binding"))
    return sorted(names)


# endregion 🔖️Reference


# region 🔖️Handlers
def budgets(ctx):
    """📏️ The size and the names of the roster of both modes."""
    return Outcome({mode: {"maximumFiles": len(roster(mode)), "roster": roster(mode)} for mode in ("prototype", "release")})


# endregion 🔖️Handlers


# region 🔖️Registration
def adapter():
    """🔮️ Oracle role only: python-json-patch reads the schema documents, the TypeScript request is judged against them."""
    return Adapter("python").oracle("budget-covers-complete-roster", budgets)


# endregion 🔖️Registration
