"""Assembles the native capture and receipt schemas from the TypeScript schemas they mirror. usage: python3 -I this.py <repo-root>"""
import json, sys, pathlib
root = pathlib.Path(sys.argv[1])
nb = root / "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build"
launcher = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher"
native = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native"
capture_directory = native / "📸️capture/🧬️schema"
receipt_directory = native / "🧾️receipts/🧬️schema"
load = lambda path: json.load(open(path, encoding="utf8"))
strip = lambda schema: {key: value for key, value in schema.items() if key not in ("$schema", "title", "$id")}
graph = strip(load(nb / "🕸️units/🧬️schema/🔣️.json"))
profile = strip(load(nb / "🕸️units/📐️profile/🧬️schema/🔣️.json"))
profile.pop("definitions")
environment = strip(load(nb / "🕸️units/📦️package/🌱️environment/🧬️schema/🔣️.json"))
projection = strip(load(nb / "🕸️units/📥️capture/🧬️schema/📋️projection.json"))
policy = load(nb / "🕸️units/📥️capture/🔣️policy.json")
planning = load(nb / "🕸️units/📥️capture/🧬️schema/📬️output.json")["definitions"]["Limits"]
observation = load(launcher / "🧾️observation/🧬️schema/🔣️.json")["definitions"]
transport = load(launcher / "🧾️observation/📮️transport/🧬️schema/🔣️.json")["definitions"]
refusal = load(launcher / "⏳️capacity-refusal/🧬️schema/🔣️.json")["definitions"]
policies = load(launcher / "🧬️schema/🔣️.json")["definitions"]
receipt = load(nb / "🧾️receipt/🧬️schema/🔣️.json")
sentence = lambda en, de: {"en": en, "de": de}
messages = {
    "captureWritten": sentence("Cargo capture written to {path}: {units} unit(s), exit {status}", "Cargo-Erfassung nach {path} geschrieben: {units} Einheit(en), Exit {status}"),
    "captureUnavailable": sentence("Cannot write the Cargo capture {path}: {reason}", "Cargo-Erfassung {path} nicht schreibbar: {reason}"),
    "captureOption": sentence("--capture needs a file path", "--capture braucht einen Dateipfad"),
    "captureUnsupported": sentence("--capture needs a compiling Cargo command (build, check, test, doc, ...)", "--capture braucht einen kompilierenden Cargo-Befehl (build, check, test, doc, ...)"),
    "planUnavailable": sentence("The Cargo compilation graph is unavailable: {reason}", "Der Cargo-Kompilationsgraph ist nicht verfügbar: {reason}"),
    "observationRefused": sentence("The Cargo invocation is not a complete successful observation: {reason}", "Der Cargo-Aufruf ist keine vollständige erfolgreiche Beobachtung: {reason}"),
    "needsJson": sentence("--message-format={format} cannot attest generated sources; use json or json-render-diagnostics", "--message-format={format} kann generierte Quellen nicht belegen; json oder json-render-diagnostics verwenden"),
    "notRun": refusal["Messages"]["const"]["en"]["notRun"],
}
text = lambda language: {name: (value if isinstance(value, str) else value[language]) for name, value in messages.items()}
de_not_run = refusal["Messages"]["const"]["de"]["notRun"]
capture_messages = {"en": text("en"), "de": text("de")}
capture_messages["de"]["notRun"] = de_not_run
digest = {"type": "string", "pattern": "^[0-9a-f]{64}$"}
capture = {
    "$schema": "http://json-schema.org/draft-07/schema#",
    "$id": "https://semio.tech/repo/cargo/native/capture/v1",
    "title": "Native repo cargo capture",
    "description": "The JSON contract of `repo cargo --capture <path>`: the exit of one Cargo invocation, its compilation graph, the units its JSON stream announced and its diagnostics. Every definition mirrors the TypeScript launcher: the graph is `readCargoCompilationGraphV1`, the observation is `createCargoInvocationObservationV1`, the policies are `CapturePolicy` and `GeneratedCapturePolicy`.",
    "definitions": {
        "PlanningLimits": planning,
        "ObservationLimits": observation["Limits"],
        "Projection": {"const": policy},
        "ProjectionSchema": projection,
        "CapacityRefusal": refusal["Policy"],
        "CapturePolicy": policies["CapturePolicy"],
        "GeneratedCapturePolicy": policies["GeneratedCapturePolicy"],
        "Messages": {"type": "object", "const": capture_messages},
        "Profile": profile,
        "CompileEnvironment": environment,
        "Graph": graph,
        "Observation": observation["Outcome"],
        "Exit": {
            "type": "object", "additionalProperties": False, "required": ["status", "signal", "capacity"],
            "properties": {"status": {"type": "integer"}, "signal": {"type": ["integer", "null"]}, "capacity": {"enum": ["none", "not-run"]}},
        },
        "Diagnostic": {
            "type": "object", "additionalProperties": False, "required": ["level", "code", "message"],
            "properties": {"level": {"type": "string", "minLength": 1}, "code": {"type": ["string", "null"]}, "message": {"type": "string"}},
        },
        "Diagnostics": {
            "type": "object", "additionalProperties": False, "required": ["errors", "warnings", "refusedUnits", "rows", "truncated"],
            "properties": {
                "errors": {"type": "integer", "minimum": 0}, "warnings": {"type": "integer", "minimum": 0}, "refusedUnits": {"type": "integer", "minimum": 0},
                "rows": {"type": "array", "maxItems": 64, "items": {"$ref": "#/definitions/Diagnostic"}}, "truncated": {"type": "boolean"},
            },
        },
        "ReceiptRef": {
            "type": "object", "additionalProperties": False, "required": ["path", "sha256"],
            "properties": {"path": {"type": "string", "minLength": 1}, "sha256": digest},
        },
        "Result": {
            "type": "object", "additionalProperties": False,
            "required": ["schema", "version", "command", "exit", "observation", "graph", "diagnostics", "receipt"],
            "properties": {
                "schema": {"const": "semio.cargo.capture/v1"}, "version": {"const": 1},
                "command": {"type": "array", "minItems": 1, "items": {"type": "string"}},
                "exit": {"$ref": "#/definitions/Exit"},
                "observation": {"anyOf": [{"$ref": "#/definitions/Observation"}, {"type": "null"}]},
                "graph": {"anyOf": [{"$ref": "#/definitions/Graph"}, {"type": "null"}]},
                "diagnostics": {"$ref": "#/definitions/Diagnostics"},
                "receipt": {"anyOf": [{"$ref": "#/definitions/ReceiptRef"}, {"type": "null"}]},
            },
        },
    },
}
definitions = dict(receipt["definitions"])
document = {key: value for key, value in receipt.items() if key not in ("$schema", "$id", "title", "definitions")}
receipt_schema = {
    "$schema": "http://json-schema.org/draft-07/schema#",
    "$id": "https://semio.tech/repo/cargo/native/receipt/v1",
    "title": "Native repo cargo receipts",
    "description": "The completed-invocation provenance receipt (`semio.cargo.provenance-receipt/v1`) and the owned-child handoff around it, exactly as the TypeScript launcher writes and reads them.",
    "definitions": {
        **definitions,
        "Receipt": document,
        "Limits": {"const": {"maximumBytes": 134217728, "progressIntervalMs": 1000}},
        "Request": transport["Request"],
        "Reply": transport["Reply"],
        "Provisional": {
            "type": "object", "additionalProperties": False, "required": ["version", "token", "sha256", "name"],
            "properties": {"version": {"const": 1}, "token": {"type": "string", "pattern": "^[a-f0-9]{32}$"}, "sha256": digest, "name": {"type": "string", "pattern": "^cargo-provisional-[a-f0-9]{32}-[a-f0-9]{12}\\.json$"}},
        },
        "Environment": {"const": {"request": "SEMIO_CARGO_RECEIPT_REQUEST", "prefix": "cargo-receipt-", "provisional": "cargo-provisional-", "directory": "semio-cargo-provenance", "owner": "SEMIO_SCRIPT_PROCESS_INVOCATION", "artifacts": "SEMIO_TEST_ARTIFACT_DIR"}},
        "Messages": {"type": "object", "const": {
            "en": {"receiptWritten": "Cargo receipt written to {path}", "receiptUnavailable": "Cannot write the Cargo receipt {path}: {reason}"},
            "de": {"receiptWritten": "Cargo-Beleg nach {path} geschrieben", "receiptUnavailable": "Cargo-Beleg {path} nicht schreibbar: {reason}"},
        }},
    },
}
dump = lambda value: json.dumps(value, indent=2, ensure_ascii=False) + "\n"
(capture_directory / "capture.json").write_text(dump(capture), encoding="utf8")
(receipt_directory / "receipt.json").write_text(dump(receipt_schema), encoding="utf8")
print(len(dump(capture)), len(dump(receipt_schema)))
subset = lambda schema, names, title: {"$schema": "http://json-schema.org/draft-07/schema#", "title": title, "description": "The constants of the full schema this crate embeds; a test proves each equals its definition.", "definitions": {name: schema["definitions"][name] for name in names}}
capture_names = ["PlanningLimits", "ObservationLimits", "Projection", "CapacityRefusal", "Messages", "Profile"]
receipt_names = ["Limits", "Environment", "Messages"]
(capture_directory / "capture-policy.json").write_text(dump(subset(capture, capture_names, "Native repo cargo capture policy subset")), encoding="utf8")
(receipt_directory / "receipt-policy.json").write_text(dump(subset(receipt_schema, receipt_names, "Native repo cargo receipt policy subset")), encoding="utf8")
