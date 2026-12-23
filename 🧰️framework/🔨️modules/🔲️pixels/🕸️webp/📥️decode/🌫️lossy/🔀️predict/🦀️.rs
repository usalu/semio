//! 🔀️ VP8 intra prediction, inverse transforms and loop filters on one plane.
//! See [RFC 6386 §12, §14 and §15](https://www.rfc-editor.org/rfc/rfc6386.html#section-12).

/// 🗺️ One reconstructed plane.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct Plane{pub samples:Vec<u8>,pub stride:usize}

fn clip(value:i32)->u8{value.clamp(0,255)as u8}
fn average3(a:u8,b:u8,c:u8)->u8{((u32::from(a)+2*u32::from(b)+u32::from(c)+2)>>2)as u8}
fn average2(a:u8,b:u8)->u8{((u32::from(a)+u32::from(b)+1)>>1)as u8}

impl Plane{
 /// 🔎️ A sample with the frame borders of the format: 127 above the plane, 129 left of it.
 fn at(&self,x:isize,y:isize)->u8{if y<0{127}else if x<0{129}else{self.samples[y as usize*self.stride+x as usize]}}
 fn set(&mut self,x:usize,y:usize,value:u8){self.samples[y*self.stride+x]=value;}
 /// 🟦️ Predicts a whole 16×16 or 8×8 block with mode 0 (DC), 1 (TM), 2 (V) or 3 (H).
 pub fn predict_block(&mut self,x0:usize,y0:usize,size:usize,mode:u8){
  let(left,top)=(x0 as isize-1,y0 as isize-1);let mut above=[0u8;16];let mut beside=[0u8;16];
  for i in 0..size{above[i]=self.at((x0+i)as isize,top);beside[i]=self.at(left,(y0+i)as isize);}
  let corner=self.at(left,top);
  let shift=size.trailing_zeros();
  let dc={
   let sum=|values:&[u8;16]|values[..size].iter().map(|v|u32::from(*v)).sum::<u32>();
   match(x0>0,y0>0){(true,true)=>(sum(&above)+sum(&beside)+size as u32)>>(shift+1),(true,false)=>(sum(&beside)+size as u32/2)>>shift,(false,true)=>(sum(&above)+size as u32/2)>>shift,_=>128}
  };
  for y in 0..size{for x in 0..size{
   let value=match mode{0=>dc as u8,1=>clip(i32::from(beside[y])+i32::from(above[x])-i32::from(corner)),2=>above[x],_=>beside[y]};
   self.set(x0+x,y0+y,value);
  }}
 }
 /// 🟪️ Predicts one 4×4 block; `top` holds the eight samples above and above-right.
 pub fn predict_sub(&mut self,x0:usize,y0:usize,mode:u8,top:[u8;8]){
  let(x,y)=(x0 as isize,y0 as isize);
  let l:[u8;4]=std::array::from_fn(|i|self.at(x-1,y+i as isize));let corner=self.at(x-1,y-1);
  let[a,b,c,d,e,f,g,h]=top;let[i,j,k,m]=l;let q=corner;
  let block:[u8;16]=match mode{
   0=>{let sum:u32=top[..4].iter().chain(&l).map(|v|u32::from(*v)).sum();[((sum+4)>>3)as u8;16]}
   1=>std::array::from_fn(|n|clip(i32::from(l[n/4])+i32::from(top[n%4])-i32::from(corner))),
   2=>{let row=[average3(q,a,b),average3(a,b,c),average3(b,c,d),average3(c,d,e)];std::array::from_fn(|n|row[n%4])}
   3=>{let column=[average3(q,i,j),average3(i,j,k),average3(j,k,m),average3(k,m,m)];std::array::from_fn(|n|column[n/4])}
   4=>{let edge=[average3(j,k,m),average3(i,j,k),average3(q,i,j),average3(a,q,i),average3(b,a,q),average3(c,b,a),average3(d,c,b)];std::array::from_fn(|n|edge[n%4+3-n/4])}
   5=>[average2(q,a),average2(a,b),average2(b,c),average2(c,d),average3(i,q,a),average3(q,a,b),average3(a,b,c),average3(b,c,d),average3(j,i,q),average2(q,a),average2(a,b),average2(b,c),average3(k,j,i),average3(i,q,a),average3(q,a,b),average3(a,b,c)],
   6=>{let edge=[average3(a,b,c),average3(b,c,d),average3(c,d,e),average3(d,e,f),average3(e,f,g),average3(f,g,h),average3(g,h,h)];std::array::from_fn(|n|edge[n%4+n/4])}
   7=>[average2(a,b),average2(b,c),average2(c,d),average2(d,e),average3(a,b,c),average3(b,c,d),average3(c,d,e),average3(d,e,f),average2(b,c),average2(c,d),average2(d,e),average3(e,f,g),average3(b,c,d),average3(c,d,e),average3(d,e,f),average3(f,g,h)],
   8=>[average2(i,q),average3(i,q,a),average3(q,a,b),average3(a,b,c),average2(j,i),average3(j,i,q),average2(i,q),average3(i,q,a),average2(k,j),average3(k,j,i),average2(j,i),average3(j,i,q),average2(m,k),average3(m,k,j),average2(k,j),average3(k,j,i)],
   _=>[average2(i,j),average3(i,j,k),average2(j,k),average3(j,k,m),average2(j,k),average3(j,k,m),average2(k,m),average3(k,m,m),average2(k,m),average3(k,m,m),m,m,m,m,m,m],
  };
  for n in 0..16{self.set(x0+n%4,y0+n/4,block[n]);}
 }
 /// ➕️ Adds the inverse DCT of `coefficients` to the 4×4 block at `(x0, y0)`.
 pub fn add_transform(&mut self,x0:usize,y0:usize,coefficients:&[i16]){
  if coefficients[..16].iter().all(|v|*v==0){return}
  let near=|a:i32|((a*20091)>>16)+a;let far=|a:i32|(a*35468)>>16;
  let mut middle=[0i32;16];
  for i in 0..4{
   let v=|n:usize|i32::from(coefficients[n+i]);
   let(a,b,c,d)=(v(0)+v(8),v(0)-v(8),far(v(4))-near(v(12)),near(v(4))+far(v(12)));
   middle[i*4..i*4+4].copy_from_slice(&[a+d,b+c,b-c,a-d]);
  }
  for i in 0..4{
   let dc=middle[i]+4;
   let(a,b,c,d)=(dc+middle[i+8],dc-middle[i+8],far(middle[i+4])-near(middle[i+12]),near(middle[i+4])+far(middle[i+12]));
   for(x,value)in[a+d,b+c,b-c,a-d].into_iter().enumerate(){let at=(y0+i)*self.stride+x0+x;self.samples[at]=clip(i32::from(self.samples[at])+(value>>3));}
  }
 }
 /// 🌀️ Filters `size` sample pairs of one edge: `at` is the first sample past the edge, `across` steps over it and `along` follows it.
 pub fn filter_edge(&mut self,at:usize,across:usize,along:usize,size:usize,limit:i32,interior:i32,threshold:i32,kind:Edge){
  let s=&mut self.samples[..];
  for n in 0..size{
   let p=at+n*along;
   let v=|s:&[u8],k:isize|i32::from(s[(p as isize+k*across as isize)as usize]);
   let(p1,p0,q0,q1)=(v(s,-2),v(s,-1),v(s,0),v(s,1));
   if 4*(p0-q0).abs()+(p1-q1).abs()>2*limit+1{continue}
   let signed=|value:i32|value.clamp(-128,127);let small=|value:i32|value.clamp(-16,15);
   let mut high=true;
   if kind!=Edge::Simple{
    let(p3,p2,q2,q3)=(v(s,-4),v(s,-3),v(s,2),v(s,3));
    if(p3-p2).abs()>interior||(p2-p1).abs()>interior||(p1-p0).abs()>interior||(q3-q2).abs()>interior||(q2-q1).abs()>interior||(q1-q0).abs()>interior{continue}
    high=(p1-p0).abs()>threshold||(q1-q0).abs()>threshold;
   }
   let mut put=|k:isize,value:i32|s[(p as isize+k*across as isize)as usize]=clip(value);
   if high{
    let a=3*(q0-p0)+signed(p1-q1);put(-1,p0+small((a+3)>>3));put(0,q0-small((a+4)>>3));
   }else if kind==Edge::Inner{
    let a=3*(q0-p0);let a1=small((a+4)>>3);let a2=small((a+3)>>3);let a3=(a1+1)>>1;
    put(-2,p1+a3);put(-1,p0+a2);put(0,q0-a1);put(1,q1-a3);
   }else{
    let a=signed(3*(q0-p0)+signed(p1-q1));let(a1,a2,a3)=((27*a+63)>>7,(18*a+63)>>7,(9*a+63)>>7);
    let p2=i32::from(s[p-3*across]);let q2=i32::from(s[p+2*across]);
    let mut put=|k:isize,value:i32|s[(p as isize+k*across as isize)as usize]=clip(value);
    put(-3,p2+a3);put(-2,p1+a2);put(-1,p0+a1);put(0,q0-a1);put(1,q1-a2);put(2,q2-a3);
   }
  }
 }
}

/// 🪚️ Which of the three VP8 filters an edge uses.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Edge{Simple,Macroblock,Inner}
