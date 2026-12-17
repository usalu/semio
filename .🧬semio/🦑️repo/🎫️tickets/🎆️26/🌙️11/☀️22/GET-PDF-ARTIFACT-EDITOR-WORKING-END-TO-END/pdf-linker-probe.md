# PDF Linker Probe

Pinned rustc wasm32-wasip2 tiny cdylib; source exports answer returning 42. Baseline capacity run 20261217T180536432Z-32440-1z6toz passed; stripped run 20261217T180624765Z-39502-ug8tub passed with --strip-all and both --keep-section flags.

Section inventory (bytes include framing):

```json
[
  {
    "file": "plain.wasm",
    "size": 2838054,
    "custom": [
      {
        "name": ".debug_abbrev",
        "bytes": 40463
      },
      {
        "name": ".debug_info",
        "bytes": 775818
      },
      {
        "name": ".debug_ranges",
        "bytes": 150362
      },
      {
        "name": ".debug_str",
        "bytes": 1310841
      },
      {
        "name": ".debug_line",
        "bytes": 486183
      },
      {
        "name": ".debug_loc",
        "bytes": 60014
      },
      {
        "name": "name",
        "bytes": 820
      },
      {
        "name": "producers",
        "bytes": 262
      },
      {
        "name": "target_features",
        "bytes": 167
      },
      {
        "name": "component-name",
        "bytes": 52
      },
      {
        "name": "producers",
        "bytes": 49
      }
    ],
    "modules": 1
  },
  {
    "file": "stripped.wasm",
    "size": 13551,
    "custom": [
      {
        "name": "producers",
        "bytes": 262
      },
      {
        "name": "target_features",
        "bytes": 167
      },
      {
        "name": "component-name",
        "bytes": 52
      },
      {
        "name": "producers",
        "bytes": 49
      }
    ],
    "modules": 1
  }
]
```

Node WebAssembly.Module validation could not run: the embedded Node environment disallows Wasm code generation. The inventory is a section-header scan, not independent validation or execution.

A separate WebAssembly engine accepted both embedded core modules through `WebAssembly.validate`. An independent byte comparison found all four outer component sections identical after excluding the embedded core section. This proves structural validation and equality of the tiny component's outer ABI declarations. The submitted execution check separately exercises the exported function and compares retained metadata bytes.

Managed execution `20261217T180808506Z-50348-uooaah` completed with exit zero. The Bun WebAssembly engine compiled and instantiated both cores. Both returned 42 from the exported `answer` function. Their core import and export lists matched, and the original and emitted producer and target-feature payloads were byte-identical. The original had one name section and the scoped link omitted it.
