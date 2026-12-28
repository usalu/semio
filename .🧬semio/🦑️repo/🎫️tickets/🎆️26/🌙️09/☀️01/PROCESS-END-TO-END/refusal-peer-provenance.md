# Refusal source peer provenance

Read-only mesh reads of `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🗣️refusal/🟦️.ts` returned divergent files. Both export `serviceRefusalTextV1(error: unknown, locale: string): string | null`.

- `g1-m08`: 913 bytes, SHA-256 `7c2294ad5e0b244bc38dc417051bccd9f733ba94ab360fe45836c203ec180a94`, mtime 1798422109779 ms. Recognizes unavailable service and exact-document-owner/authenticated-authority refusals.
- `g1-m21`: 733 bytes, SHA-256 `58fd756a86b2d01ef1c711c237dff29cfa426afb21d38f23c6dda75e9003eb80`, mtime 1798423672944 ms. Recognizes unavailable service and inference capacity.

Command for each peer (replace origin):

```sh
repo fleet mesh call g1-m21 read --json --input='{"paths":["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🗣️refusal/🟦️.ts"]}'
```

The live repository symbol search failed with an unexpected response; no live replacement or legitimate move was established. The peers do not establish which behavioral version is authoritative. No source was changed.
