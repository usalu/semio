"""🧱️ Oracle of the DWG container: ezdwg, a DWG reader that shares no code with the writer, verifies the checksums, decompresses the sections, decodes the bit codes and walks the object map of the file the subject wrote.

@see https://github.com/ezdwg/ezdwg
@see ./🥒️.feature
"""
import ezdwg

from semio_repo_test import Adapter, Outcome

HEADER = ("insunits", "lunits", "luprec", "textsize", "ltscale")


def opened(ctx):
    """📖️ Writes the subject's raw DWG bytes to disk and opens them with ezdwg."""
    path = ctx.artifact("oracle", "scene.dwg")
    with open(path, "wb") as handle:
        handle.write(ctx.subject_raw_bytes("typescript"))
    return path, ezdwg.read(path)


def number(value):
    return float(value)


def container(ctx):
    path, document = opened(ctx)
    header = document.header_variables()
    entries = ezdwg.raw.list_object_map_entries(path)
    headers = ezdwg.raw.list_object_headers(path)
    names = set(ezdwg.raw.list_object_type_names(path))
    modelspace = document.modelspace()
    polylines = list(modelspace.query("LWPOLYLINE"))
    texts = list(modelspace.query("TEXT"))
    return Outcome(
        {
            "version": document.version,
            "units": document.units,
            "header": {
                **{name: number(header[name]) if name in ("textsize", "ltscale") else header[name] for name in HEADER},
                "extmin": [number(value) for value in header["extmin"]],
                "extmax": [number(value) for value in header["extmax"]],
            },
            "objects": len(entries),
            "recordsSized": len(headers) == len(entries) and all(item[2] > 0 for item in headers),
            "types": {"LAYER": "LAYER" in names, "LWPOLYLINE": "LWPOLYLINE" in names, "TEXT": "TEXT" in names},
            "polylines": len(polylines),
            "texts": len(texts),
        }
    )


def bit_codes(ctx):
    _, document = opened(ctx)
    rows = [[[number(x), number(y)] for x, y, _ in entity.dxf["points"]] for entity in document.modelspace().query("LWPOLYLINE")]
    return Outcome({"polylines": rows})


def json_text(ctx):
    _, document = opened(ctx)
    rows = [{"text": entity.dxf["text"], "at": [number(entity.dxf["insert"][0]), number(entity.dxf["insert"][1])], "height": number(entity.dxf["height"])} for entity in document.modelspace().query("TEXT")]
    return Outcome({"texts": rows})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("container-model", container)
        .oracle("container-sheet", container)
        .oracle("container-empty", container)
        .oracle("container-large", container)
        .oracle("bit-codes", bit_codes)
        .oracle("json-text", json_text)
    )
