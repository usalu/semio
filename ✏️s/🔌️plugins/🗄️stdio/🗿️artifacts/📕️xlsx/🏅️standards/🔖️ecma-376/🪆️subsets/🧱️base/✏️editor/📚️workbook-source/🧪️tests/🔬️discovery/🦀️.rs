//! 📚 Bounded workbook entry discovery laws.
use super::workbook_entries::{WorkbookEntriesCursor,WorkbookEntryStatus};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::XmlNode;

fn element(name:&str,attributes:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode {
    let mut node=XmlNode::Element{name:name.into(),attrs:Vec::new(),children};
    let XmlNode::Element{attrs,..}=&mut node else{unreachable!()};
    for (name,value) in attributes {attrs.push(Default::default());let attr=attrs.last_mut().unwrap();attr.name=(*name).into();attr.value=(*value).into();}
    node
}

#[test]
fn ordered_entries_are_held_until_acknowledged_on_the_same_root(){
    let rows:Vec<_>=include_str!("sheets.tsv").lines().map(|line|{let v:Vec<_>=line.split('\t').collect();(v[0].parse::<usize>().unwrap(),v[1],v[2])}).collect();
    for namespace in ["http://schemas.openxmlformats.org/spreadsheetml/2006/main","http://purl.oclc.org/ooxml/spreadsheetml/main"] {
        let sheets=element("sheets",&[],vec![element("sheet",&[("name",rows[0].1),("r:id",rows[0].2)],vec![]),element("other",&[],vec![]),element("sheet",&[("name",rows[1].1),("r:id",rows[1].2)],vec![])]);
        let root=element("workbook",&[("xmlns",namespace),("xmlns:r","http://schemas.openxmlformats.org/officeDocument/2006/relationships")],vec![sheets]);
        let changed=root.clone();let mut cursor=WorkbookEntriesCursor::default();
        assert_eq!(cursor.advance(&root,0).unwrap(),(0,WorkbookEntryStatus::Progress));
        assert_eq!(cursor.advance(&root,1).unwrap(),(1,WorkbookEntryStatus::Progress));
        assert!(cursor.advance(&changed,1).is_err());
        let mut actual=Vec::new();let mut complete=false;
        for _ in 0..10000 {
            let (work,status)=cursor.advance(&root,1).unwrap();assert!(work<=1);
            match status {
                WorkbookEntryStatus::Progress=>{},
                WorkbookEntryStatus::Ready=>{let entry=cursor.entry(&root).unwrap().unwrap();actual.push((entry.0,entry.1.to_owned(),entry.2.to_owned()));assert!(!cursor.acknowledge(&root,0).unwrap());assert_eq!(cursor.entry(&root).unwrap(),Some(entry));assert!(cursor.acknowledge(&root,1).unwrap());},
                WorkbookEntryStatus::Complete=>{complete=true;break},
            }
        }
        assert!(complete);let expected:Vec<_>=rows.iter().map(|(i,name,id)|(*i,(*name).to_owned(),(*id).to_owned())).collect();assert_eq!(actual,expected);
    }
}

#[test]
fn invalid_workbook_namespace_is_refused(){
    let root=element("workbook",&[("xmlns","urn:unrelated")],vec![]);let mut cursor=WorkbookEntriesCursor::default();
    assert!((0..1000).any(|_|cursor.advance(&root,1).is_err()));
}
