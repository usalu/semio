export default {
  "schema": "semio.bim.ifc-lturn-scope/v1",
  "fixtureRoot": "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🏗️ifc/🧪️tests/🔬️unit",
  "fixtures": [
    {
      "unit": "m",
      "file": "lturn-m.ifc",
      "sha256": "54c4aac05e8a68c047d7e6d200ebb02d3ba6eefe188363bb19ba8bf95ef06b9f"
    },
    {
      "unit": "mm",
      "file": "lturn-mm.ifc",
      "sha256": "2de1ca2f6b4a688f99c7d959bd10a081f8b4f611bfa73b9df24ee1fc1b3350d8"
    }
  ],
  "stairId": "ifc-0000000000000000000500",
  "landingId": "ifc-0000000000000000000503",
  "storeyId": "ifc-0000000000000000000003",
  "stair": {
    "start": {
      "x": 0,
      "y": 0
    },
    "direction": 0,
    "width": 1,
    "flight": {
      "LTurn": {
        "split": 0.5,
        "turn": "Left"
      }
    },
    "top": {
      "Unconnected": {
        "height": 1.2
      }
    },
    "max_riser": 0.15,
    "min_tread": 0.32,
    "stringer": {
      "kind": "None",
      "width": 0,
      "depth": 0
    },
    "nosing": 0,
    "tread_thickness": 0.04,
    "riser": "Open",
    "landing_depth": 1,
    "winders": 0
  },
  "tolerance": 0.000001
} as const;
