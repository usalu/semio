use super::*;
#[path = "../../../🧳️native-lifecycle/🌱️construction/🧪️tests/🧰️leaf/🦀️.rs"]
mod laws;
use crate::snapshot::original::EnergyModelSnapshot;

#[derive(Debug, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
enum Operation { Create(CreateDoor), Delete(crate::DeleteDoor) }
impl From<CreateDoor> for Operation { fn from(value: CreateDoor) -> Self { Self::Create(value) } }
impl From<crate::DeleteDoor> for Operation { fn from(value: crate::DeleteDoor) -> Self { Self::Delete(value) } }

impl protocol::Mutation<EnergyModelSnapshot> for Operation {
    type Diff = crate::diff::original::EnergyModelDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[<CreateDoor as protocol::MutationLeaf>::DESCRIPTOR, <crate::DeleteDoor as protocol::MutationLeaf>::DESCRIPTOR];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        match self {
            Self::Create(_) => &<CreateDoor as protocol::MutationLeaf>::DESCRIPTOR,
            Self::Delete(_) => &<crate::DeleteDoor as protocol::MutationLeaf>::DESCRIPTOR,
        }
    }
}

#[test]
fn original_door_creation_checks_each_ring_point_and_preserves_cancelled_children() {
    laws::run::<CreateDoor, Operation>(
        include_str!("🧫️fixtures/rings.json"),
        |post| {
            let doors = &post.model.geometry.get().doors;
            (0..doors.len()).map(|index| doors.get(index).unwrap().id.0).collect()
        },
        |operation| match operation {
            Operation::Delete(door) => door.id.0,
            _ => panic!("a created door must undo through its typed removal"),
        },
    );
}
