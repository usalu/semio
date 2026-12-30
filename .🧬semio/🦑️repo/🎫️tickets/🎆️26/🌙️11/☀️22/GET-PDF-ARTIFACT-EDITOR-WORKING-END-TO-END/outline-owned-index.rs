const ROOT:u32=u32::MAX;
#[derive(Default)] struct Item { children:Vec<Item> }
struct Index { rows:Vec<[u32;2]>, limited:bool }
impl Index {
 fn build(root:&[Item],cap:usize)->Result<Self,()> {
  let mut rows=Vec::new(); let mut stack=vec![(ROOT,root.iter().enumerate())]; let mut limited=false;
  while let Some((parent,iter))=stack.last_mut() {
   let Some((slot,item))=iter.next() else {stack.pop();continue};
   if rows.len()==cap {limited=true;break}
   let index=u32::try_from(rows.len()).map_err(|_|())?;let slot=u32::try_from(slot).map_err(|_|())?;
   rows.try_reserve(1).map_err(|_|())?;rows.push([*parent,slot]);
   if !item.children.is_empty(){stack.try_reserve(1).map_err(|_|())?;stack.push((index,item.children.iter().enumerate()));}
  }
  Ok(Self{rows,limited})
 }
 fn path(&self,mut index:usize)->Option<Vec<usize>> {let mut p=Vec::new();loop{let [parent,slot]=*self.rows.get(index)?;p.try_reserve(1).ok()?;p.push(slot as usize);if parent==ROOT{break}index=parent as usize;}p.reverse();Some(p)}
 fn lookup<'a>(&self,root:&'a[Item],index:usize)->Option<&'a Item>{let p=self.path(index)?;let mut slice=root;let mut result=None;for slot in p{let item=slice.get(slot)?;result=Some(item);slice=&item.children;}result}
}
#[test] fn flat_and_limit(){let root=(0..4098).map(|_|Item::default()).collect::<Vec<_>>();let full=Index::build(&root,4098).unwrap();assert!(!full.limited);assert_eq!(full.path(4097).unwrap(),vec![4097]);assert!(full.lookup(&root,4097).is_some());let cut=Index::build(&root,4097).unwrap();assert!(cut.limited);assert_eq!(cut.rows.len(),4097);assert!(cut.lookup(&root[..2],4096).is_none());}
#[test] fn preorder_and_empty(){let root=vec![Item{children:vec![Item::default(),Item{children:vec![Item::default()]}]},Item::default()];let x=Index::build(&root,10).unwrap();assert_eq!((0..5).map(|i|x.path(i).unwrap()).collect::<Vec<_>>(),vec![vec![0],vec![0,0],vec![0,1],vec![0,1,0],vec![1]]);assert!(!Index::build(&[],0).unwrap().limited);assert!(Index::build(&root,0).unwrap().limited);}
