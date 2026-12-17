use super::*;

#[test]
fn typed_owner_precedes_its_dependencies() {
    for row in include_str!("close-owner.csv").lines().skip(1) {
        let mut fields = row.split(',');
        let rung = match fields.next().unwrap() {
            "Begin" => CloseRung::Begin,
            "GrantedMounted" => CloseRung::GrantedMounted,
            "InstanceOwner" => CloseRung::InstanceOwner,
            "DocumentArchive" => CloseRung::DocumentArchive,
            "OwnedStores" => CloseRung::OwnedStores,
            "RetainedFields" => CloseRung::RetainedFields,
            "ToolLeaseAdmission" => CloseRung::ToolLeaseAdmission,
            "DocumentWindowAdmission" => CloseRung::DocumentWindowAdmission,
            "CancellationSlots" => CloseRung::CancellationSlots,
            "CancellationIssuer" => CloseRung::CancellationIssuer,
            "FinalBackings" => CloseRung::FinalBackings,
            "Uncovered" => CloseRung::Uncovered,
            _ => panic!("unknown rung"),
        };
        let pending = fields.next().unwrap() == "1";
        let expected = fields.next().unwrap() == "1";
        assert_eq!(typed_owner_precedes(rung, pending), expected, "{row}");
    }
}
