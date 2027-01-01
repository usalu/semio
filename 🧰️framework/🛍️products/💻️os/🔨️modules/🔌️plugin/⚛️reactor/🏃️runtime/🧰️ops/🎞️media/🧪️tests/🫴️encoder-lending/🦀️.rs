//! 🫴️ The media encoder law: a command's identity control lends none of the ports a native encoder requires.
use super::with_media_encoder;
use semio_framework::{MediaClass,MediaForm,MediaType,MediaWireFormat};
use semio_framework_value::{RetainedCloneGrant,ValueRefusalKind,native_encoding::NativeEncodeProgress};
use semio_os_kernel::io::control::NativeSnapshotEncodeOwner;
use semio_os_kernel::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority,Observer};
use semio_plugin_decl_app::MediaArtifactOperationFailure;
use semio_plugin_document_media::{copy_media_text_parts,structured_media_artifact};

/// ⚖️ The bare identity control refuses the encoding a port export runs; the lent ports encode the same parts, and a drawing larger than one turn's grant is moved out whole.
#[test]
fn a_port_export_encodes_under_an_identity_control_that_lends_no_ports(){
    let law:serde_json::Value=serde_json::from_str(include_str!("../../🧫️fixtures/🫴️encoder-lending/🔣️.json")).unwrap();
    let text=|key:&str|law[key].as_str().unwrap().to_owned();
    let(port,schema,payload)=(text("port"),text("schema"),text("payload"));
    let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original fixture caller admission");
    let mut context=caller.context();
    let cx=&mut context;
    let mut observe=|_:NativeEncodeProgress|true;
    let mut identity=EntityIdentityAuthority::new(law["identityMaximumBytes"].as_u64().unwrap() as usize,&mut observe as &mut Observer<'_>).expect("original identity authority");
    let grant=cx.retained_grant();
    let bare=identity.encode(|native|{let mut encoder=NativeSnapshotEncodeOwner::new(native,grant);copy_media_text_parts(&port,&schema,&payload,&mut encoder)}).expect_err("a bare identity control cannot encode media");
    assert_eq!(bare.kind,ValueRefusalKind::UnsupportedOwner);
    assert_eq!(&*bare.message,text("bareRefusal"));
    let parts=identity.encode(|native|with_media_encoder(native,cx,|encoder,_|copy_media_text_parts(&port,&schema,&payload,encoder).map_err(MediaArtifactOperationFailure::from))).expect("the lent ports encode the media parts");
    assert_eq!(parts,(port.clone(),schema.clone(),payload));
    let number=|key:&str|law["turnGrant"][key].as_u64().unwrap() as usize;
    let turn=RetainedCloneGrant{maximum_items:number("items"),maximum_copy_bytes:number("copyBytes"),maximum_capacity_bytes:number("capacityBytes"),maximum_release_bytes:number("releaseBytes"),maximum_depth:number("depth")};
    let drawing="d".repeat(turn.maximum_copy_bytes+1);
    let mut artifact=None;
    cx.with_retained_loan(turn,|cx|{
        let copied=identity.encode(|native|with_media_encoder(native,cx,|encoder,_|copy_media_text_parts(&port,&schema,&drawing,encoder).map_err(MediaArtifactOperationFailure::from)));
        assert!(copied.is_err(),"a drawing larger than the turn's grant cannot be copied");
        let mut json=drawing.clone();
        artifact=Some(identity.encode(|native|with_media_encoder(native,cx,|encoder,_|structured_media_artifact(&port,MediaType{class:MediaClass::TwoD,form:MediaForm::Vector},&schema,&mut json,encoder).map_err(MediaArtifactOperationFailure::from))).expect("a drawing larger than the turn's grant is exported whole"));
        Ok(())
    }).expect("the narrowed turn settles");
    let artifact=artifact.expect("exported");
    assert_eq!(law["structuredWire"],"document");
    assert_eq!(law["refusedWire"],"binary");
    assert!(matches!(&artifact.descriptor.wire,MediaWireFormat::Document{schema:actual} if actual==&schema));
    assert!(!matches!(&artifact.descriptor.wire,MediaWireFormat::Binary{..}));
    assert_eq!(artifact.data,drawing.as_bytes());
    let fuel=cx.fuel_remaining();
    drop(context);
    caller.retire(fuel).expect("original fixture paid terminal retirement");
}
