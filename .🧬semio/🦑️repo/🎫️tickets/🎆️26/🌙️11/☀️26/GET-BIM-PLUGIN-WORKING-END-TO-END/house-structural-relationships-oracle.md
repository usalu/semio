# House Structural Membership and Aggregate Oracle

The portable verify-house-structural-relationships.py independently reads IFC4 with IfcOpenShell. Run 20261213T060039056Z-29548-wgcmc1 passed both historical captures: 🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc (SHA-256 86eb1eb50f2bc316b46bbb7779b0a4770e77cd947856ef5d0950ad914d1b2025) and 🗑️generated/house-content-preview/ifc-flight-without-body.ifc (SHA-256 086009f7b431d1599100a2f9360da21428ac8a69122a747503e6777c07043195).

Each #4115 is an IfcRelAssignsToGroup pointing to IfcStructuralAnalysisModel #3600 and the same exact ordered sequence of 36 IfcStructuralMember IDs. Source keys begin bm-b-support, c-b-support, then four slabs sl-a, sl-b, sl-g, sl-u, followed by ordered walls from w-a-east to w-u-west. The first two members are curves, and the remaining 34 are surfaces. #4116 declares project #466 as RelatingContext and project library #13 as its sole RelatedDefinition. #4117–4130 exactly match the parent and ordered child IDs embedded in the script, including the project/site/building/storey/space hierarchy and stair, railing, and ramp component cohorts.

This checks captured output and IFC references with an independent library; it does not compile or execute staged Rust. The second capture intentionally differs in flight body and is a historical comparator, not a fresh source-matched runtime.
