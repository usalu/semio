# Native natural-file decode export

The held `bim-native-repaired` facade omits `NaturalFileDecodeFailure`; the live plugin facade already reexports it with the other natural-file types. Live facade SHA-256 `2aa61736cd92cac77ee420aa4d59bf89779168ee6c338f47f04ea79f968357c4`; held SHA-256 `e7c208db50a5219d9a8237d24c890f4bc837eadc2aafe9742193f10e9dc054ff`. The owning natural-file media enum is part of `NaturalFileDecodeCursor::advance` and is reexported through the app declaration, so the facade export is the canonical API, not an adapter.

The direct facade consumers are the TXT editor, PDF controlled import, and XLSX controlled import. Their imports provide compile-time verification on the next relevant real model build; no Rust build was run here. The next held source capture must contain the live facade bytes.
