# MCP publication admission diagnostics

Smoke 20261220T235234901Z-90016-clphvq recorded an Artifact capture and owned settlement AggregateError, but gateway interpolation discarded its members. The captured attempt does not establish the underlying capture or cleanup error. The source capture owner preserves primary and settlement failures in AggregateError; the gateway now formats bounded original members for its admission diagnostic, without changing capture, cleanup or retry semantics. The schema limits eight failures and 1,024 characters.

Neutral nested-error and cycle fixtures passed with SQLite comparison 20261220T235546981Z-2436-n869jp. No smoke or compiler was restarted. A fresh genuine admission is needed to reveal the original nested causes.
