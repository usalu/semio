# Multi-page natural file imports

The [guest probe](guest-open.mjs) adds four cases with `--large --open`. The inputs derive from the neutral Station façade bill fixture with 32 individually identified and priced positions. JSON, GAEB X82, ÖNORM ONLV and SIA E1S all passed an independent TypeScript readback before guest execution. JSDOM also parsed both XML fixtures. The round-trip assertions compare Tendering field values and the exact source bytes for the three norm formats.

| Format | Encoded import command bytes | 4 KiB command pages |
| --- | ---: | ---: |
| Tendering JSON | 8,281 | 3 |
| GAEB X82 | 15,567 | 4 |
| ÖNORM ONLV | 16,020 | 4 |
| SIA E1S | 18,129 | 5 |

The command driver validates the owner, sequence, command kind, generation, instance and page coordinates on each accepted, backpressured or completed command. Page acceptance advances to the next page, while backpressure retries the same page. The terminal cursor equals the page count. A completion before the final page is offered fails the probe.

The previous linked guest imported and exported the four single-page control files. It assembled each large command and rejected all four at the natural-file decoder with `UnsupportedOwner: natural-file codec requires a controlled decoder for this input size`. The earlier `--profiles` roster reproduced its existing result on that build, with 11 completed round trips followed by the same rejection on the 7,743-byte SIA set.

Run [the verifier](verify-tender-wasm.mjs) with the linked component path, `--release --reuse --large --open` and Node's TypeScript transform enabled. The results below include the linked decoder.

## Buffered decoder verification

Tender now admits original files through the framework's buffered natural-file decoder. It advances input under the job's work and fuel grants, then invokes the existing whole-file parser once. This allows cancellation between input slices. Parsing itself still runs to completion within the final slice. The direct Rust profile limits remain in force.

Both the initial and repeat release runs passed with `--release --codec --mount --large --profiles --open --browser`. The table above measures the app-channel commands. The saved files contained 8,165, 15,452, 15,904 and 18,014 bytes respectively. Tendering matched as parsed JSON. The three standards matched byte for byte. The smaller mixed-rate archive that exposed the synchronous decoder refusal passed in both runs. These cases test the buffered multi-page command route, separately from the shell's streaming file picker.

## Updated Hub release with 1,000 positions

The optimized wasm32-wasip2 component was linked with 128 code generation units. Its primary core measured 172,046,764 bytes and contained 414,538 functions before optional optimization. This component is separate from the static Pages build. The release probe uses `--release --codec --mount --large --thousand --profiles --open --browser`. Use `--reuse` only with the same transpiled component. Add `--fixture=thousand.onlv` or another exact generated filename to isolate a case.

| 1,000 positions | Input bytes | Import command pages | Saved bytes |
| --- | ---: | ---: | ---: |
| Tendering JSON | 257,132 | 63 | 182,400 |
| GAEB X82 | 369,238 | 91 | 369,238 |
| ÖNORM ONLV | 379,214 | 93 | 379,214 |
| SIA CRBX | 565,371 | 139 | 565,371 |

The TypeScript codecs independently generated and reopened all four files using the same neutral bill as the native suite. JSON comparison ignores whitespace and object key ordering. Each standards file must match byte for byte.

The optional `--retain-open` stress case keeps every document in one guest and shares one operation budget across all commands. The first 16 cases passed together in Node and Chrome. With four additional large files, the initial Node probe completed JSON and X82, then exceeded its poll allowance on ONLV and CRBX. A longer run remained pending on ONLV and exhausted the original operation's copy allowance. Both files passed separately in both hosts. This does not establish support for retaining 20 open documents in one guest. No framework grants were increased.

The final run used an independent guest and operation per document, reusing compiled modules. The probe checked capture, import, save, close acceptance and retirement, including receipt acknowledgements. All 20 cases passed in each of Node and Chrome 157.0.8103.79. Both hosts mounted Source, Positions and Preview for all four editors. The 601,637-byte descriptor matched the installed Pack exactly and the JSON descriptor matched structurally for 13 applications. These checks do not exercise installed desktop Store history.
