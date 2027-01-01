//! 🧪️ Canonical OBJ records match the independent geometry fixture.
use super::*;

#[test]
fn canonical_obj_records_match_fixture_and_refuse_short_output() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🧪️tests/🧫️fixtures/⏱️incremental-records/🔣️.json")).unwrap();
    let vertices = fixture["vertices"].as_array().unwrap().iter().map(|p| ObjVertex { x:p[0].as_f64().unwrap(), y:p[1].as_f64().unwrap(), z:p[2].as_f64().unwrap(), w:None , color: None }).collect::<Vec<_>>();
    let texcoords = fixture["texcoords"].as_array().unwrap().iter().map(|p| ObjTexCoord { u:p[0].as_f64().unwrap(), v:p[1].as_f64().unwrap(), w:None }).collect::<Vec<_>>();
    let normals = fixture["normals"].as_array().unwrap().iter().map(|p| ObjNormal { x:p[0].as_f64().unwrap(), y:p[1].as_f64().unwrap(), z:p[2].as_f64().unwrap() }).collect::<Vec<_>>();
    let face = [0,1,2].map(|i| ObjFaceVertex { vertex:i, texcoord:Some(i), normal:Some(i) });
    let mut actual = Vec::new();
    let mut verify = |record: ObjRecord<'_>| {
        let size = obj_record_size(&record).unwrap();
        let mut bytes = vec![0x5a; size];
        assert_eq!(write_obj_record(&record, &mut bytes[..size - 1]), None);
        assert!(bytes.iter().all(|byte| *byte == 0x5a));
        assert_eq!(write_obj_record(&record, &mut bytes), Some(size));
        actual.extend(bytes);
    };
    for value in &vertices { verify(ObjRecord::Vertex(value)); }
    for value in &texcoords { verify(ObjRecord::TexCoord(value)); }
    for value in &normals { verify(ObjRecord::Normal(value)); }
    verify(ObjRecord::Object(fixture["object"].as_str().unwrap()));
    verify(ObjRecord::Triangle(&face));
    assert_eq!(std::str::from_utf8(&actual).unwrap(), fixture["sample"].as_str().unwrap());
    let invalid = fixture["invalidReference"].as_u64().unwrap() as u32;
    let invalid_face = [0,1,2].map(|_| ObjFaceVertex { vertex:invalid, texcoord:None, normal:None });
    assert!(obj_record_size(&ObjRecord::Triangle(&invalid_face)).is_none());
    for (index, (texcoord, normal)) in [(None,None),(Some(0),None),(None,Some(0)),(Some(0),Some(0))].into_iter().enumerate() {
        let value = ObjFaceVertex { vertex:0, texcoord, normal };
        let mut output = String::new();
        write_face_vertex(&mut output, &value).unwrap();
        assert_eq!(output, fixture["references"][index].as_str().unwrap());
    }
}

#[test]
fn paid_obj_record_rejects_short_grants_and_cancels() {
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    let vertex = ObjVertex { x:1.0, y:2.0, z:3.0, w:None , color: None };
    let record = ObjRecord::Vertex(&vertex); let mut writer = ObjRecordWriter::new();
    let demand = writer.demand(&record).unwrap();
    let grant = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:demand.copy_bytes, maximum_depth:demand.depth, ..Default::default() };
    let mut destination = vec![0x5a; obj_record_size(&record).unwrap()];
    let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
    let denied = AuthoringWallet::new(short, 1).run(short, 1, |effect| writer.step(&record, &mut destination, effect).unwrap()).unwrap().unwrap().output;
    assert_eq!(denied.copied_items, 0); assert!(!writer.is_terminal()); assert!(destination.iter().all(|byte| *byte == 0x5a));
    let cancellation = writer.cancel_demand();
    let cancel_grant = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:cancellation.copy_bytes, maximum_depth:cancellation.depth, ..Default::default() };
    assert_eq!(AuthoringWallet::new(cancel_grant, 1).run(cancel_grant, 1, |effect| writer.cancel(effect).unwrap()).unwrap().unwrap().output.copied_items, 1);
    assert!(writer.is_terminal()); assert!(destination.iter().all(|byte| *byte == 0x5a));
    let mut writer = ObjRecordWriter::new();
    assert_eq!(AuthoringWallet::new(grant, 1).run(grant, 1, |effect| writer.step(&record, &mut destination, effect).unwrap()).unwrap().unwrap().output.copied_items, 1);
    assert_eq!(std::str::from_utf8(&destination).unwrap(), "v 1 2 3\n");
}

#[test]
fn paid_obj_measure_matches_fixture_before_sink_allocation() {
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🧪️tests/🧫️fixtures/⏱️incremental-records/🔣️.json")).unwrap();
    let vertices=fixture["vertices"].as_array().unwrap().iter().map(|p|ObjVertex{x:p[0].as_f64().unwrap(),y:p[1].as_f64().unwrap(),z:p[2].as_f64().unwrap(),w:None, color: None }).collect::<Vec<_>>();
    let uvs=fixture["texcoords"].as_array().unwrap().iter().map(|p|ObjTexCoord{u:p[0].as_f64().unwrap(),v:p[1].as_f64().unwrap(),w:None}).collect::<Vec<_>>();
    let normals=fixture["normals"].as_array().unwrap().iter().map(|p|ObjNormal{x:p[0].as_f64().unwrap(),y:p[1].as_f64().unwrap(),z:p[2].as_f64().unwrap()}).collect::<Vec<_>>();
    let face=[0,1,2].map(|i|ObjFaceVertex{vertex:i,texcoord:Some(i),normal:Some(i)});
    let mut records=Vec::new();for v in &vertices{records.push(ObjRecord::Vertex(v))}for uv in &uvs{records.push(ObjRecord::TexCoord(uv))}for n in &normals{records.push(ObjRecord::Normal(n))}records.push(ObjRecord::Object(fixture["object"].as_str().unwrap()));records.push(ObjRecord::Triangle(&face));
    let mut measure=ObjRecordMeasure::new(records.len());
    for record in &records {let d=measure.demand(record).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_depth:d.depth,..Default::default()};let short=RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..grant};let before=measure.output_bytes();assert_eq!(AuthoringWallet::new(short,1).run(short,1,|effect|measure.step(record,effect).unwrap()).unwrap().unwrap().output.copied_items,0);assert_eq!(measure.output_bytes(),before);assert_eq!(AuthoringWallet::new(grant,1).run(grant,1,|effect|measure.step(record,effect).unwrap()).unwrap().unwrap().output.copied_items,1);}
    assert!(measure.ready());assert_eq!(measure.output_bytes(),Some(fixture["sample"].as_str().unwrap().len()));
}

#[test]
fn paid_obj_record_stream_matches_fixture_and_cancels_without_mutation() {
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedUtf8Buffer};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../🧪️tests/🧫️fixtures/⏱️incremental-records/🔣️.json")).unwrap();
    let vertices=fixture["vertices"].as_array().unwrap().iter().map(|p|ObjVertex{x:p[0].as_f64().unwrap(),y:p[1].as_f64().unwrap(),z:p[2].as_f64().unwrap(),w:None, color: None }).collect::<Vec<_>>();
    let uvs=fixture["texcoords"].as_array().unwrap().iter().map(|p|ObjTexCoord{u:p[0].as_f64().unwrap(),v:p[1].as_f64().unwrap(),w:None}).collect::<Vec<_>>();
    let normals=fixture["normals"].as_array().unwrap().iter().map(|p|ObjNormal{x:p[0].as_f64().unwrap(),y:p[1].as_f64().unwrap(),z:p[2].as_f64().unwrap()}).collect::<Vec<_>>();
    let face=[0,1,2].map(|i|ObjFaceVertex{vertex:i,texcoord:Some(i),normal:Some(i)});
    let mut records=Vec::new();for v in &vertices{records.push(ObjRecord::Vertex(v))}for uv in &uvs{records.push(ObjRecord::TexCoord(uv))}for n in &normals{records.push(ObjRecord::Normal(n))}records.push(ObjRecord::Object(fixture["object"].as_str().unwrap()));records.push(ObjRecord::Triangle(&face));
    let expected=fixture["sample"].as_str().unwrap();
    for cancel_after in [Some(1usize),None] {
        let mut sink=RetainedUtf8Buffer::new(expected.len());let d=sink.reserve_demand();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_depth:d.depth,..Default::default()};
        AuthoringWallet::new(grant,1).run(grant,1,|effect|{assert!(effect.performed(1).unwrap());let progress=sink.reserve(effect.grant()).unwrap();*effect.actual()=Some(progress.retained_capacity_bytes);}).unwrap().unwrap();
        let mut stream=ObjRecordStream::new();let mut emitted=0;
        for record in &records {
            let d=stream.start_demand(record).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_depth:d.depth,..Default::default()};let short=RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..grant};
            assert_eq!(AuthoringWallet::new(short,1).run(short,1,|effect|stream.start(record,effect).unwrap()).unwrap().unwrap().output.copied_items,0);
            assert_eq!(AuthoringWallet::new(grant,1).run(grant,1,|effect|stream.start(record,effect).unwrap()).unwrap().unwrap().output.copied_items,1);
            while !stream.record_complete(){let d=stream.emit_demand(&sink).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes+16,maximum_depth:d.depth,..Default::default()};let short=RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..grant};let before=sink.len();assert_eq!(AuthoringWallet::new(short,1).run(short,1,|effect|stream.emit(&mut sink,effect).unwrap()).unwrap().unwrap().output.copied_items,0);assert_eq!(sink.len(),before);assert_eq!(AuthoringWallet::new(grant,1).run(grant,1,|effect|stream.emit(&mut sink,effect).unwrap()).unwrap().unwrap().output.copied_items,1);}
            emitted+=1;if cancel_after==Some(emitted){break}
        }
        if cancel_after.is_some(){let before=sink.original().unwrap().to_owned();let d=stream.cancel_demand();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_depth:d.depth,..Default::default()};assert_eq!(AuthoringWallet::new(grant,1).run(grant,1,|effect|stream.cancel(effect).unwrap()).unwrap().unwrap().output.copied_items,1);assert_eq!(sink.original(),Some(before.as_str()));}
        else{assert_eq!(sink.original(),Some(expected));}
        let d=sink.take_demand().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_depth:d.depth,..Default::default()};let value=AuthoringWallet::new(grant,1).run(grant,1,|effect|{assert!(effect.performed(1).unwrap());sink.take(effect.grant()).unwrap().unwrap().0}).unwrap().unwrap().output;drop(value);sink.begin_close();assert!(sink.terminal_is_empty());
    }
}

#[test]
fn rgb_vertices_roundtrip_and_reject_ambiguous_values() {
    let source = "v 0 0 0 1 0.5 0 # rgb\nv 1 0 0 # xyz\nv 0 1 0 1 # weight\nf 1 2 3\n";
    let snapshot = super::decode_obj(source).unwrap();
    assert_eq!(snapshot.vertices[0].color, Some([1.0, 0.5, 0.0]));
    assert_eq!(snapshot.vertices[1].color, None);
    assert_eq!(snapshot.vertices[2].w, Some(1.0));
    assert_eq!(super::decode_obj(&super::encode_obj(&snapshot).unwrap()).unwrap(), snapshot);
    for vertex in ["v 0 0 0 1 0\n", "v 0 0 0 1 0 0 1\n", "v 0 0 0 NaN 0 0\n", "v 0 0 0 1.5 0 0\n"] { assert!(super::decode_obj(vertex).is_err()); }
}

#[test]
fn invalid_vertex_color_is_refused_by_natural_encoders() {
    let mut snapshot = ObjSnapshot::default();
    snapshot.vertices.push(ObjVertex { x: 0.0, y: 0.0, z: 0.0, w: Some(1.0), color: Some([1.0, 0.5, 0.0]) });
    assert!(encode_obj(&snapshot).is_err());
    assert!(obj_record_size(&ObjRecord::Vertex(&snapshot.vertices[0])).is_none());
    snapshot.vertices[0].w = None;
    snapshot.vertices[0].color = Some([f64::NAN, 0.0, 0.0]);
    assert!(encode_obj(&snapshot).is_err());
    assert!(obj_record_size(&ObjRecord::Vertex(&snapshot.vertices[0])).is_none());
}
