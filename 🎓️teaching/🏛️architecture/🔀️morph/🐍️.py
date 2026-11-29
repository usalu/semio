"""🔀 Morph facade: re-exports of the declarative transition API and the shared tokens. The full-morph executor is reached only through `stage.transition`; its recipes are not part of the public surface.

Domain-neutral; Manim only. Reference: https://docs.manim.community/en/stable/reference/manim.animation.transform.Transform.html
"""

from __future__ import annotations

import importlib

_token = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🪙️token.🐍️")
_stage = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🎭️stage.🐍️")
_spec = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.📋️spec.🐍️")

INK, MUTED, DATA, GOOD, WARN, DARK, KINDS = _token.INK, _token.MUTED, _token.DATA, _token.GOOD, _token.WARN, _token.DARK, _token.KINDS
token, travel, tether = _token.token, _token.travel, _token.tether

stage, Stage = _stage.stage, _stage.Stage
load, parse, dump, validate = _spec.load, _spec.parse, _spec.dump, _spec.validate
Problem, SpecError = _spec.Problem, _spec.SpecError
