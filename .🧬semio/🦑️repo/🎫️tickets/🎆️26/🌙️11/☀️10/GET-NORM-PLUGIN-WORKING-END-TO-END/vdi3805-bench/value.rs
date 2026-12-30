pub use derives::*;
pub trait ToValue{fn to_value(&self)->DslValue;fn to_value_controlled(&self,_:&mut NativeEncodeControl<'_>)->Result<DslValue,ValueError>{todo!()}} pub trait FromValue:Sized{fn from_value(v:DslValue)->Result<Self,ValueError>;}
#[derive(Debug,Clone,PartialEq)] pub struct ValueError; impl std::fmt::Display for ValueError{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"ve")}}
#[derive(Debug,Clone,PartialEq)] pub enum ValueRefusalKind{InvalidValue}
impl ValueError{pub fn new(_:ValueRefusalKind,_:impl Into<String>)->Self{ValueError}}
#[derive(Debug,Clone,Copy,PartialEq)] pub enum Number{UInt(u64),Int(i64),Float(f64)} impl Number{pub fn as_f64(&self)->f64{match self{Self::UInt(v)=>*v as f64,Self::Int(v)=>*v as f64,Self::Float(v)=>*v}}}
#[derive(Debug,Clone,PartialEq)] pub enum DslValue{Null,Bool(bool),Number(Number),String(String),Array(Vec<DslValue>),Object(Vec<(String,DslValue)>)}
impl DslValue{pub fn as_f64(&self)->Option<f64>{if let Self::Number(n)=self{Some(n.as_f64())}else{None}}pub fn as_u64(&self)->Option<u64>{self.as_f64().map(|v|v as u64)}pub fn as_str(&self)->Option<&str>{if let Self::String(s)=self{Some(s)}else{None}}pub fn as_bool(&self)->Option<bool>{if let Self::Bool(s)=self{Some(*s)}else{None}}pub fn float(v:f64)->Self{Self::Number(Number::Float(v))}pub fn uint(v:u64)->Self{Self::Number(Number::UInt(v))}pub fn get(&self,k:&str)->Option<&DslValue>{if let Self::Object(e)=self{e.iter().find(|(n,_)|n==k).map(|(_,v)|v)}else{None}}pub fn as_array(&self)->Option<&Vec<DslValue>>{if let Self::Array(a)=self{Some(a)}else{None}}}
pub struct NativeEncodeControl<'a>(std::marker::PhantomData<&'a ()>);
pub mod retained_clone{pub mod ordered_map{use std::collections::BTreeMap;use std::borrow::Borrow;
#[derive(Debug,Clone,PartialEq)] pub struct RetainedOrderedMap<K:Ord,V>(BTreeMap<K,V>);
impl<K:Ord,V> Default for RetainedOrderedMap<K,V>{fn default()->Self{Self(BTreeMap::new())}}
impl<K:Ord,V> RetainedOrderedMap<K,V>{pub fn new()->Self{Self::default()}
pub fn get<Q:Ord+?Sized>(&self,k:&Q)->Option<&V> where K:Borrow<Q>{self.0.get(k)}pub fn get_mut<Q:Ord+?Sized>(&mut self,k:&Q)->Option<&mut V> where K:Borrow<Q>{self.0.get_mut(k)}
pub fn contains_key<Q:Ord+?Sized>(&self,k:&Q)->bool where K:Borrow<Q>{self.0.contains_key(k)}
pub fn cold_insert(&mut self,k:K,v:V)->Option<V>{self.0.insert(k,v)}pub fn cold_remove<Q:Ord+?Sized>(&mut self,k:&Q)->Option<V> where K:Borrow<Q>{self.0.remove(k)}pub fn cold_clear(&mut self){self.0.clear()}
pub fn keys(&self)->impl Iterator<Item=&K>{self.0.keys()}pub fn values(&self)->impl Iterator<Item=&V>{self.0.values()}pub fn iter(&self)->impl Iterator<Item=(&K,&V)>{self.0.iter()}pub fn is_empty(&self)->bool{self.0.is_empty()}pub fn len(&self)->usize{self.0.len()}}
impl<K:Ord,V,const N:usize> From<[(K,V);N]> for RetainedOrderedMap<K,V>{fn from(a:[(K,V);N])->Self{a.into_iter().collect()}}
impl<'a,K:Ord,V> IntoIterator for &'a RetainedOrderedMap<K,V>{type Item=(&'a K,&'a V);type IntoIter=std::collections::btree_map::Iter<'a,K,V>;fn into_iter(self)->Self::IntoIter{self.0.iter()}}
impl<K:Ord,V> FromIterator<(K,V)> for RetainedOrderedMap<K,V>{fn from_iter<T:IntoIterator<Item=(K,V)>>(i:T)->Self{Self(i.into_iter().collect())}}
}}

pub fn field<T:FromValue>(v:&DslValue,k:&str)->Result<T,ValueError>{T::from_value(match v.get(k){Some(x)=>x.clone(),None=>DslValue::Null})}
pub fn tag(k:&str,v:DslValue)->DslValue{let DslValue::Object(mut e)=v else{panic!()};e.insert(0,("kind".into(),DslValue::String(k.into())));DslValue::Object(e)}
use retained_clone::ordered_map::RetainedOrderedMap as M;
impl ToValue for String{fn to_value(&self)->DslValue{DslValue::String(self.clone())}} impl FromValue for String{fn from_value(v:DslValue)->Result<Self,ValueError>{v.as_str().map(str::to_owned).ok_or(ValueError)}}
impl ToValue for bool{fn to_value(&self)->DslValue{DslValue::Bool(*self)}} impl FromValue for bool{fn from_value(v:DslValue)->Result<Self,ValueError>{v.as_bool().ok_or(ValueError)}}
impl ToValue for f64{fn to_value(&self)->DslValue{DslValue::float(*self)}} impl FromValue for f64{fn from_value(v:DslValue)->Result<Self,ValueError>{v.as_f64().ok_or(ValueError)}}
macro_rules! u{($($t:ty)*)=>{$(impl ToValue for $t{fn to_value(&self)->DslValue{DslValue::uint(*self as u64)}} impl FromValue for $t{fn from_value(v:DslValue)->Result<Self,ValueError>{match v{DslValue::Number(Number::UInt(n))=>n.try_into().map_err(|_|ValueError),_=>Err(ValueError)}}})*}} u!(u8 u16 u32 u64 usize);
impl<T:ToValue> ToValue for Vec<T>{fn to_value(&self)->DslValue{DslValue::Array(self.iter().map(T::to_value).collect())}} impl<T:FromValue> FromValue for Vec<T>{fn from_value(v:DslValue)->Result<Self,ValueError>{if let DslValue::Array(a)=v{a.into_iter().map(T::from_value).collect()}else{Err(ValueError)}}}
impl<T:ToValue,const N:usize> ToValue for [T;N]{fn to_value(&self)->DslValue{DslValue::Array(self.iter().map(T::to_value).collect())}} impl<T:FromValue,const N:usize> FromValue for [T;N]{fn from_value(v:DslValue)->Result<Self,ValueError>{Vec::<T>::from_value(v)?.try_into().map_err(|_|ValueError)}}
impl<T:ToValue> ToValue for Option<T>{fn to_value(&self)->DslValue{self.as_ref().map_or(DslValue::Null,T::to_value)}} impl<T:FromValue> FromValue for Option<T>{fn from_value(v:DslValue)->Result<Self,ValueError>{if v==DslValue::Null{Ok(None)}else{T::from_value(v).map(Some)}}}
impl<T:ToValue> ToValue for M<String,T>{fn to_value(&self)->DslValue{DslValue::Object(self.iter().map(|(k,v)|(k.clone(),v.to_value())).collect())}} impl<T:FromValue> FromValue for M<String,T>{fn from_value(v:DslValue)->Result<Self,ValueError>{if let DslValue::Object(e)=v{e.into_iter().map(|(k,v)|Ok((k,T::from_value(v)?))).collect()}else{Err(ValueError)}}}
impl Number{pub fn is_integer(&self)->bool{!matches!(self,Self::Float(_))}}
impl DslValue{pub fn int(v:i64)->Self{Self::Number(Number::Int(v))}}
pub fn parse_json(s:&str)->Option<DslValue>{let b=s.as_bytes();let mut i=0;let v=pv(b,&mut i)?;ws(b,&mut i);(i==b.len()).then_some(v)}
fn ws(b:&[u8],i:&mut usize){while *i<b.len()&&b[*i].is_ascii_whitespace(){*i+=1}}
fn pv(b:&[u8],i:&mut usize)->Option<DslValue>{ws(b,i);match *b.get(*i)?{b'{'=>{*i+=1;let mut e=vec![];loop{ws(b,i);if b[*i]==b'}'{*i+=1;return Some(DslValue::Object(e))}if b[*i]==b','{*i+=1;continue}let DslValue::String(k)=pv(b,i)? else{return None};ws(b,i);if b[*i]!=b':'{return None}*i+=1;e.push((k,pv(b,i)?))}}b'['=>{*i+=1;let mut e=vec![];loop{ws(b,i);if b[*i]==b']'{*i+=1;return Some(DslValue::Array(e))}if b[*i]==b','{*i+=1;continue}e.push(pv(b,i)?)}}b'"'=>{*i+=1;let mut o=vec![];while b[*i]!=b'"'{if b[*i]==b'\\'{*i+=1}o.push(b[*i]);*i+=1}*i+=1;Some(DslValue::String(String::from_utf8(o).ok()?))}_=>{let s=*i;while *i<b.len()&&!b",]} ".contains(&b[*i]){*i+=1}match std::str::from_utf8(&b[s..*i]).ok()?{"null"=>Some(DslValue::Null),"true"=>Some(DslValue::Bool(true)),"false"=>Some(DslValue::Bool(false)),t=>t.parse::<u64>().map(DslValue::uint).ok().or_else(||t.parse().ok().map(DslValue::float))}}}}
