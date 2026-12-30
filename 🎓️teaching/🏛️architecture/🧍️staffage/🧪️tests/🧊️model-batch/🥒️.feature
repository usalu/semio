@capability-staffage-model-batch
@oracle-fflate-staffage-model-batch
@comparison-ordered-json-v1
Feature: The batch export of the 3D models
  One command writes the complete 3D model set of the catalog into a build directory that is not checked in: per asset a GLB per pose (seven variants inside), an FBX per clip, the
  neutral model JSON of every pose and clip and the ZIP of all of them, plus a manifest with asset, pose or clip, view, file, bytes, SHA-256 and triangle count. Assets are streamed one
  at a time, the bytes are deterministic, a run resumes where files still hash to the manifest, and the run is cancellable.

  THE REFERENCES are node:crypto SHA-256, fflate for the ZIP and the single exports of the library, which the batch must equal byte for byte. The subject names the checks it claims; the oracle runs the batch and judges its files with the references.

  @id-set-and-manifest
  @level-long
  @mode-differential
  Scenario: The set and its manifest
    Given two assets
    When the batch runs
    Then every planned file exists once, the manifest lists exactly those files with their bytes and hashes, every path is at most 256 characters and the ZIP holds each file once

  @id-single-exports-equal
  @level-long
  @mode-differential
  Scenario: A pose and a clip of one id stay apart
    Given an asset whose pose and clip share an id
    When the batch runs
    Then both model documents exist under different names and every file equals the single export

  @id-scales-never-deleted
  @level-long
  @mode-differential
  Scenario: A run never deletes the files of another scale
    Given a run with scale 50 and then a run with scale 100 into the same directory
    Then the 1:50 files survive byte for byte, the manifest lists both scales, a full run adds the missing scales, and a changed asset rewrites only the selected scales

  @id-deterministic-bytes
  @level-long
  @mode-differential
  Scenario: The bytes are deterministic
    Given two runs into two directories
    Then the manifests and every file are identical

  @id-resume
  @level-long
  @mode-differential
  Scenario: A run resumes
    Given a finished run
    When it runs again, with a damaged file, with a damaged ZIP and with force
    Then nothing is rewritten, only the damaged file is rewritten, only the ZIP is rewritten, everything is rewritten

  @id-resume-by-producer
  @level-long
  @mode-differential
  Scenario: A run resumes only files of the same producing code
    Given a manifest with stale keys and a source tree
    When the batch runs again and the producer digest is computed
    Then every file is rewritten, the key reacts to each of its parts and the digest equals an independent SHA-256 and reacts to a change

  @id-unauthored-listed
  @level-quick
  @mode-differential
  Scenario: An asset without an authored scale is listed
    Given a catalog with an asset whose four scales are unavailable
    Then the run lists it as not exported and naming it is refused

  @id-cancellation
  @level-long
  @mode-differential
  Scenario: A run is cancellable
    Given a running batch
    When the signal aborts
    Then it stops, leaves no temporary file and a manifest of the finished assets, and resumes from them

  @id-command-line
  @level-quick
  @mode-differential
  Scenario: The command line is checked in both languages
    Given a malformed command line
    Then the refusal names the flag in English and in German

  @id-emit-loops-cancel
  @level-quick
  @mode-differential
  Scenario: The emit loops of the export command are cancellable
    Given an export of many frames
    When the signal aborts after the evaluation
    Then no file is written

  @id-seasonal-houses
  @level-quick
  @mode-differential
  Scenario: Batch export carries a house season
    Given a catalog house and a requested month
    When a model is exported in winter and then in summer
    Then its neutral model and ZIP contain site details and the summer export replaces the winter cache entry

  @id-seasonal-site-plan
  @level-quick
  @mode-differential
  Scenario: House site plan export follows calendar and weather
    Given a house with a site plan and its authored site
    When a snowy winter date and a clear summer date are exported as SVG
    Then the results differ and the seasonal site plans have distinct filenames
