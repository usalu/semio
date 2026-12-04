# PDF Oracle Fixture Guard

The schema requires the inputs appropriate to each named case and excludes incompatible fields. Existing five-name relation coverage and source-byte inequality checks were already present. The runner also verifies metadata-only geometry and title differences, and that the empty page is empty.

Seven neutral mutations exercise duplicate identity, wrong relation, missing inputs and incompatible fields against the existing Ajv validator. `repo tools exec --light node -- <browser>/🔮️check.mjs` passed the seven schema rejections and all five PDF.js/canvas oracle cases. The registered graph route and browser journeys were not run; this direct lightweight invocation avoids the shared graph slot.

An independent rerun from the workspace root with the same registered Node executable and exact owner script exited 0. The output listed the same PDF, metadata-only, edited rectangle, empty page, and malformed-document cases. The negative schema assertions run before that output.
