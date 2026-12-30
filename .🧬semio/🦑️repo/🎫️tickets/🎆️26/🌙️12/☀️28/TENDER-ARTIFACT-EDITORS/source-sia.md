# SIA 451 source conditions

Commercial review inspects fixed-width records in a stand-alone E1S or the verified primary member of a CRBX archive. Supported CRBX files retain their verified Semio companion. The source fields use the original E1S addresses, which can differ from companion position codes when the E1S uses reserve positions.

| Record | Displayed source data |
| --- | --- |
| C | Record and condition IDs, mode, marker, label and exact raw record text |
| C 203 | VAT rate as a two-decimal string |
| C 501 and 502 | Explicit discount amount and rate as two-decimal strings |
| G quantity unit and amount | Explicit quantity unit, signed quantity at three decimals, unit price at two decimals and price status |

A missing numeric field is omitted. A negative signed zero remains visible. Unknown C records are shown literally. Record-level summaries and trailer fields are left unclassified because the supported reader does not establish their meaning.

Multiple VAT or nonzero discount conditions yield limited, inspection-only rows. When multiple VAT entries are present, the shared model’s tax field takes the neutral value zero and the exact printed rates remain in the condition fields. Strict import and source preservation still reject both cases.

All 31 focused SIA reader, preservation and commercial review tests passed. Decimal.js independently checked fixed-width values and signs. The tests also used fflate to package foreign CRBX variants and exercised ZIP checksum refusal and verified companion recovery. A targeted TypeScript check passed with library declarations skipped.

The example generator produces one E1S and one CRBX with two VAT entries, a negative discount amount and rate, and an unknown condition. Both produce the same review fields and limited projection.

```sh
ticket='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS'
python3 "$ticket/make-commercial-sia-example.py"
```

Open `🗑️generated/commercial-source-sia/source-conditions.e1s` or `🗑️generated/commercial-source-sia/source-conditions.crbx` from the ticket with the source review action.
