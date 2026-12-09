@capability-replication-representation-ownership
@oracle-replication-io-protobufjs
@comparison-ordered-json-v1
Feature: Replication Representation Ownership
  Text, binary and diff representations belong to I/O, never to the semantic mutation, causal and sync-protocol
  owners. The neutral ownership fixture shared://🏛️ownership/🔣️.json is valid under the schema
  🚪️io/🧬️schema/🏛️ownership/🔣️.json. minimatch decides every path boundary, Ajv every schema verdict, node:crypto
  every digest and protobufjs every wire byte independently of the repository's own matcher, validator, digest and
  codecs.

  @id-ownership-boundary
  @level-fundamental
  @mode-differential
  Scenario: Semantic owners do not own wire or text representations
    Given the language-neutral representation ownership fixture shared://🏛️ownership/🔣️.json
    When the Rust and TypeScript owners of every codec, trait, canonical tree and task input are read
    Then every declared codec, trait and canonical tree lives in the I/O owner of its representation and no semantic owner keeps or aliases it
    And the independent minimatch globs accept the same ownership boundary

  @id-ownership-schema
  @level-fundamental
  @mode-differential
  Scenario: Closed neutral ownership agrees with an independent schema oracle
    Given the language-neutral representation ownership fixture shared://🏛️ownership/🔣️.json
    When the fixture, a fixture with a semantic binary owner, with a duplicate function and with a foreign member are validated
    Then both validators accept only the committed fixture

  @id-bootstrap-corpus
  @level-fundamental
  @mode-differential
  Scenario: The bootstrap corpus has a closed schema and independent SHA-256 digests
    Given the original artifact bootstrap corpus and its closed schema
    When the corpus and a corpus with a foreign source authority are validated and the pack and spr bytes are digested
    Then both validators accept only the committed corpus and the digests equal node:crypto

  @id-frame-bytes
  @level-fundamental
  @mode-differential
  Scenario: Client and server frame bytes agree with independent protobuf bodies
    Given the committed client and server wire frames of the original wire fixtures
    When each frame is decoded and encoded again
    Then the lane, the frame fields and the bytes equal what protobufjs reads and writes

  @id-primitive-bytes
  @level-fundamental
  @mode-differential
  Scenario: Binary primitive bytes match the neutral corpus and protobufjs
    Given the neutral binary primitive corpus of the I/O binary owner
    When varints, text, bytes, hashes, booleans, doubles and byte vectors are written and read back
    Then the bytes and the decoded values equal what protobufjs produces

  @id-backbone-batches
  @level-fundamental
  @mode-differential
  Scenario: The strict document backbone corpus keeps its ceilings, malformed inputs and independent protobuf bytes
    Given the original thirty-case document backbone batch corpus
    When every batch is decoded, encoded again and read at an offset inside a larger buffer
    Then ten batches are accepted with the protobufjs bytes and twenty are denied with their committed outcome and reason

  @id-presence-peers
  @level-fundamental
  @mode-differential
  Scenario: Presence peers keep the complete strict corpus and protobuf bytes
    Given the original presence peer corpus
    When every peer is decoded and its canonical bytes are produced
    Then accepted peers equal the committed fields and protobufjs bytes and rejected peers consume nothing
