//! 🧪️ Projection wire fixtures against the public channel contract.
use semio_os_channel::projection::*;

    #[test]
    fn portable_wire_and_refusals() {
        let schema: serde_json::Value = serde_json::from_str(include_str!("projection-wire.json")).unwrap();
        let expected = schema["pollVector"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let request = ProjectionRequest { instance: 1, sequence: 2, operation: 1, action: ProjectionAction::Poll };
        assert_eq!(request.encode().unwrap(), expected);
        assert_eq!(ProjectionRequest::decode(&expected), Some(request));
        let actions = [ProjectionAction::Begin { receipt: [7;32], maximum: 4096 }, ProjectionAction::Poll, ProjectionAction::Page { offset: 4, maximum: 4 }, ProjectionAction::Acknowledge, ProjectionAction::Cancel];
        for action in actions {
            let request = ProjectionRequest { instance: 1, sequence: 1, operation: 1, action };
            let bytes = request.encode().unwrap();
            assert_eq!(ProjectionRequest::decode(&bytes), Some(request));
            let mut trailing = bytes.clone(); trailing.push(0);
            assert!(ProjectionRequest::decode(&trailing).is_none());
            for end in 0..bytes.len() { assert!(ProjectionRequest::decode(&bytes[..end]).is_none()); }
        }
        assert!(ProjectionRequest { action: ProjectionAction::Page { offset: 0, maximum: 4097 }, ..request }.encode().is_none());
        let page = ProjectionRequest { action: ProjectionAction::Page { offset: 4, maximum: 4 }, ..request };
        let mut reply = page.encode().unwrap()[..28].to_vec();
        reply[..8].copy_from_slice(b"SEMPRJ1O");
        reply.extend_from_slice(&[3, 1]); reply.extend_from_slice(&4u64.to_le_bytes()); reply.extend_from_slice(&[1, 2]);
        assert_eq!(ProjectionReply::decode(page, &reply), Some(ProjectionReply::Page { offset: 4, terminal: true, data: &[1, 2] }));
        reply[20] = 2;
        assert_eq!(ProjectionReply::decode(page, &reply), None);
    }
