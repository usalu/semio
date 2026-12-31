use std::cell::Cell;
fn main() {
 let count=100_000usize; let ranks: Vec<_>=(0..8).map(|i|i*count/8).collect();
 let values: Vec<_>=(0..count).map(|i| ((i as u64).wrapping_mul(6364136223846793005).rotate_left(17),i)).collect();
 let mut all=values.clone(); let a=Cell::new(0usize); all.sort_by(|x,y| {a.set(a.get()+1);x.cmp(y)});
 let mut partial=values; let b=Cell::new(0usize); let mut start=0;
 for &rank in &ranks {partial[start..].select_nth_unstable_by(rank-start,|x,y|{b.set(b.get()+1);x.cmp(y)});start=rank+1;}
 for rank in ranks {assert_eq!(partial[rank],all[rank]);}
 println!("stable full sort comparisons={} partition comparisons={}",a.get(),b.get());
}
