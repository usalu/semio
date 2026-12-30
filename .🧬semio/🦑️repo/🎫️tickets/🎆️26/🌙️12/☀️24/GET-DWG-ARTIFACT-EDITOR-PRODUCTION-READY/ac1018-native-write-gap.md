# 🧱 AC1018 native write gap

The AC1018 editor shares the AC1024 macro. Both reference_birth and the unknown/empty example selected by ShellHost New use the complete AC1024 from_drawing constructor. Named examples likewise route to the AC1024 example package. Direct file-header inspection found that the sibling AC1018 architectural asset starts AC1024 (148638 bytes), and the sibling demo asset starts AC1024 (22 bytes); switching examples cannot supply the older format. The sibling demo snapshot constructor also explicitly calls the AC1024 constructor.

The AC1018 binary serializer delegates to the AC1024 encode_dwg. Its unwritable_version guard rejects any content-bearing AC1018 snapshot because the actual object streams are R2010; only a preamble-only snapshot can receive an AC1018 stamp. The 22-byte preamble path writes the six-byte sentinel and maintenance/codepage fields but has no sections or native object streams and is not a complete editable document. Restamping the birth would cause save refusal; bypassing the guard would mislabel R2010 bytes.

There is a shared R2004-family page/container compressor and section layout, but the canonical writer feeds it R2010 header and class sections, R2010 entity and object bodies, UTF-16 separate string streams, and R2010 outer object framing with a handle-stream-size field. AC1018 requires its own compatible header and inline codepage class/string layouts, object body and common fields, and R2004 framing without that outer handle-stream-size field. Import has older-version decoders and existing acadrust-generated older-version test coverage, but no sibling AC1018 object or document writer was found. New-document metadata alone is not a viable independent writer slice.

The neutral ac1018-native-birth-regression.json records the end-to-end contract for an implementation, including independently opening the emitted file and verifying edited geometry. No writer code or birth behavior was changed, and no new native test was run.

## Output version guard

The shared editor now checks the snapshot version against the version declared by its native Save action before calling the writer. An AC1024 snapshot can no longer be delivered by the AC1018 Save route as AC1018. This prevents a misleading file; a full AC1018 writer and correct AC1018 new-document birth are still required. Six neutral version cases passed a SQLite exact-byte comparison in repo run `20261227T010133930Z-35482-3rbz76`. Both native regressions, including a direct AC1018 editor Save call, were discovered and queued in session 79431.
