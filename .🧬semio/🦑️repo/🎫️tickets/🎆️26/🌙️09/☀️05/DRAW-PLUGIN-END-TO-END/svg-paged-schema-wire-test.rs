use semio_framework_value::{FromValue,ToValue,PagedList};
use svg_document_real::component::document::SvgNode;
#[test]
fn actual_paged_svg_node_keeps_array_wire_shape_and_roundtrips(){
 let children=(0..128).map(|i|SvgNode::Element{name:format!("g{i}"),attrs:Vec::new(),children:PagedList::new()}).collect::<Vec<_>>();
 let expected=children.to_value();let root=SvgNode::Element{name:"svg".into(),attrs:Vec::new(),children:children.into()};
 assert_eq!(root.value_at_path(&["children"]).unwrap(),expected);let wire=root.to_value();let decoded=SvgNode::from_value(wire).unwrap();assert_eq!(decoded,root);
}

#[test]
fn paged_conformance_stack_preserves_preorder(){
 let children=(0..128).map(|i|SvgNode::Element{name:format!("g{i}"),attrs:Vec::new(),children:PagedList::new()}).collect();let root=SvgNode::Element{name:"svg".into(),attrs:Vec::new(),children};
 let mut names=Vec::new();let mut pending:Vec<<&'_ semio_framework_value::PagedList<SvgNode,{usize::MAX}> as IntoIterator>::IntoIter>=Vec::new();let mut root_pending=Some(&root);loop{let node=if let Some(root)=root_pending.take(){root}else{let Some(nodes)=pending.last_mut()else{break};let Some(node)=nodes.next()else{pending.pop();continue;};node};if let SvgNode::Element{name,children,..}=node{names.push(name.as_str());pending.push(children.iter());}}
 assert_eq!(names.len(),129);assert_eq!(names[0],"svg");for (i,name) in names.iter().skip(1).enumerate(){assert_eq!(*name,format!("g{i}"));}
}
