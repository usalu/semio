def optimize(source):
 marker='  for y in 0..8{for x in 0..8{let mut value=0.;for u in 0..8{value+=if u==0'
 assert source.count(marker)==1
 source=source.replace(marker, '   let mut cosine=[0.0f64;64];for pos in 0..8{for u in 0..8{cosine[pos*8+u]=((2*pos+1)as f64*u as f64*std::f64::consts::PI/16.).cos();}}\n'+marker,1)
 a='((2*x+1)as f64*u as f64*std::f64::consts::PI/16.).cos()';b='((2*y+1)as f64*u as f64*std::f64::consts::PI/16.).cos()'
 assert source.count(a)==source.count(b)==1
 return source.replace(a,'cosine[x*8+u]').replace(b,'cosine[y*8+u]')

def restore(source):
 marker='   let mut cosine=[0.0f64;64];for pos in 0..8{for u in 0..8{cosine[pos*8+u]=((2*pos+1)as f64*u as f64*std::f64::consts::PI/16.).cos();}}\n'
 assert source.count(marker)==1
 source=source.replace(marker,'',1)
 a='((2*x+1)as f64*u as f64*std::f64::consts::PI/16.).cos()';b='((2*y+1)as f64*u as f64*std::f64::consts::PI/16.).cos()'
 assert source.count('cosine[x*8+u]')==source.count('cosine[y*8+u]')==1
 return source.replace('cosine[x*8+u]',a).replace('cosine[y*8+u]',b)
