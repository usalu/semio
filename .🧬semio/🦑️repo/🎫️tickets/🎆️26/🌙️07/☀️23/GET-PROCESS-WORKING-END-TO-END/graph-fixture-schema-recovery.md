# Graph Fixture Schema Recovery

Revision capture requires the graph fixture schema as an exact bounded input; the file was missing and peers g1-m02, g1-m21, g1-m04 and g1-m10 also reported it missing. The capture path and custody checks were retained.

The schema was reconstructed from both observation test consumers, the shared fixture cases, and the actual fixture publication and deferral result shapes. Four closed definitions describe publication facts, maintenance ownership, receiver transitions and maintenance deferral. In focused run `20261220T163320654Z-97431-wrmhr1`, Ajv and the repository validator accepted all shared owner and transition vectors and the two result shapes, and both rejected an extra field for each. The physical custody integration and full promotion require foreground verification.
