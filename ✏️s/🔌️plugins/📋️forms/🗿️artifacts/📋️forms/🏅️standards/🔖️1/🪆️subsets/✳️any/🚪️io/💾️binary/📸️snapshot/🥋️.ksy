meta:
  id: forms_snapshot
  endian: le
seq:
  - id: magic
    contents: [0x89, 0x53, 0x45, 0x4d, 0x0d, 0x0a, 0x1a, 0x0a]
  - id: token_length
    type: u4
  - id: token
    type: str
    size: token_length
    encoding: UTF-8
  - id: pack
    size-eos: true
    doc: pack file, see the sibling protocol
