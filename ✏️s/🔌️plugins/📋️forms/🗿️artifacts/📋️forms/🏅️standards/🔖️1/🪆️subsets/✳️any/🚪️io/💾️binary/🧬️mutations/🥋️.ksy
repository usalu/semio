meta:
  id: forms_mutation
  endian: le
seq:
  - id: format
    contents: [1]
  - id: ordinal
    type: u1
  - id: value
    size-eos: true
    doc: wire value of the payload, see the sibling abnf
