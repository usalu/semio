import sys,os
R='/Users/ueli/Documents/semio/';O='/private/tmp/claude-501/s/062377882812/scratchpad/overlay/'
V='🧰️framework/🔨️modules/🌱️value/';X=V+'✨️derive/⚙️expansion/'
E=[]
def e(p,o,n,c=1):E.append((p,o,n,c))
# --- plain derive
f=X+'🦀️.rs'
e(f,'''    let reads = fields.iter().map(|field| {
        let ident = &field.ident;
        let wire_name = &field.wire_name;
        if field.attrs.skip {
            let missing = match &field.attrs.default {
                FieldDefault::Path(path) => {
                    let path: syn::Path = syn::parse_str(path).expect("valid default path");
                    quote! { #path() }
                }
                FieldDefault::Bare | FieldDefault::None => quote! { ::std::default::Default::default() },
            };''','''    let container_default = container_default_birth(fields.iter().map(|field| &field.attrs), container, value_crate);
    let reads = fields.iter().map(|field| {
        let ident = &field.ident;
        let wire_name = &field.wire_name;
        if field.attrs.skip {
            let missing = match &field.attrs.default {
                FieldDefault::Path(path) => {
                    let path: syn::Path = syn::parse_str(path).expect("valid default path");
                    quote! { #path() }
                }
                FieldDefault::None if container.default => container_default_field(ident, value_crate),
                FieldDefault::Bare | FieldDefault::None => quote! { ::std::default::Default::default() },
            };''')
e(f,'''            (FieldDefault::Bare, _, false) | (FieldDefault::None, true, false) => quote! { ::std::default::Default::default() },
''','''            (FieldDefault::Bare, _, false) => quote! { ::std::default::Default::default() },
            (FieldDefault::None, true, false) => container_default_field(ident, value_crate),
''')
e(f,'''        #deny_check
        #(#reads)*
        Ok(Self { #(#assigns),* })''','''        #deny_check
        #container_default
        #(#reads)*
        Ok(Self { #(#assigns),* })''')
e(f,'''fn from_value_struct_fields(''','''/// 🌱️ Declares the lazily built container default: the struct's own `Default` is born at the first missing field, and what no field took retires with the decode.
/// @see https://serde.rs/container-attrs.html#default
fn container_default_birth<'a>(mut fields: impl Iterator<Item = &'a FieldAttrs>, container: &ContainerAttrs, value_crate: &syn::Path) -> proc_macro2::TokenStream {
    if container.default && fields.any(takes_container_default) {
        quote! { #[allow(unused_mut, unused_variables)] let mut __container_default: ::core::option::Option<#value_crate::DecodedValue<Self>> = ::core::option::Option::None; }
    } else {
        quote! {}
    }
}

/// 🌱️ A missing field without a default of its own takes the container's; a flattened field is never missing.
fn takes_container_default(attrs: &FieldAttrs) -> bool {
    matches!(attrs.default, FieldDefault::None) && !attrs.flatten && (attrs.skip || !attrs.required)
}

/// 🌱️ Moves one missing field out of the container default.
fn container_default_field(ident: &syn::Ident, value_crate: &syn::Path) -> proc_macro2::TokenStream {
    quote! {
        ::core::mem::take(&mut __container_default.get_or_insert_with(|| #value_crate::DecodedValue::new(<Self as ::core::default::Default>::default(), <Self as #value_crate::FromValue>::retire_decoded)).get_mut().#ident)
    }
}

fn from_value_struct_fields(''')
# --- controlled derive
g=X+'🎚️controlled-output/🦀️.rs'
e(g,'use super::{ContainerAttrs, FieldAttrs, FieldDefault, field_wire_name,','use super::{ContainerAttrs, FieldAttrs, FieldDefault, container_default_birth, container_default_field, field_wire_name,')
e(g,'fn controlled_field_default(ty:&syn::Type,attrs','fn controlled_field_default(ident:&syn::Ident,ty:&syn::Type,attrs')
e(g,'''        return Ok(quote!{<#ty as #c::FromValue>::default_value_controlled(control)})
''','''        if container.default&&matches!(attrs.default,FieldDefault::None){let field=container_default_field(ident,c);return Ok(quote!{<#ty as #c::FromValue>::admit_default_controlled(#field,control)})}
        return Ok(quote!{<#ty as #c::FromValue>::default_value_controlled(control)})
''')
e(g,'controlled_field_default(ty,&attrs,container,&wire,c)','controlled_field_default(ident,ty,&attrs,container,&wire,c)')
e(g,'''    let count=fields.named.len();
    Ok(quote!{#deny control.begin_stage(#count)?;#(#reads)* Ok''','''    let count=fields.named.len();let parsed=fields.named.iter().map(|field|parse_field_attrs(&field.attrs)).collect::<syn::Result<Vec<_>>>()?;let container_default=container_default_birth(parsed.iter(),container,c);
    Ok(quote!{#deny control.begin_stage(#count)?;#container_default #(#reads)* Ok''')
e(g,'''fn controlled_field_encode(''','''/// 📏️ Sums the heap of every field; an owner with a custom converted field cannot measure itself.
pub(super) fn owned_heap_body(input:&DeriveInput,c:&syn::Path)->syn::Result<proc_macro2::TokenStream>{
    let body=|fields:&Fields,constructor:proc_macro2::TokenStream|->syn::Result<proc_macro2::TokenStream>{
        let attrs=fields.iter().map(|field|parse_field_attrs(&field.attrs)).collect::<syn::Result<Vec<_>>>()?;
        if attrs.iter().any(|attrs|attrs.skip||attrs.effective_deserialize_with().is_some()&&!attrs.native_octets()){return Ok(quote!{#constructor{..}=>::core::option::Option::None})}
        let names=(0..attrs.len()).map(|index|format_ident!("__field_{index}")).collect::<Vec<_>>();
        let pattern=match fields{Fields::Named(named)=>{let idents=named.named.iter().map(|field|&field.ident);quote!{#constructor{#(#idents:#names),*}}},Fields::Unnamed(_)=>quote!{#constructor(#(#names),*)},Fields::Unit=>constructor};
        Ok(quote!{#pattern=>{let __bytes=0usize;#(let __bytes=__bytes.checked_add(#c::FromValue::owned_heap_bytes(#names)?)?;)*::core::option::Option::Some(__bytes)}})
    };
    match &input.data{
        Data::Struct(data)=>{let arm=body(&data.fields,quote!{Self})?;Ok(quote!{match self{#arm}})},
        Data::Enum(data)if data.variants.is_empty()=>Ok(quote!{match *self{}}),
        Data::Enum(data)=>{let arms=data.variants.iter().map(|variant|{let name=&variant.ident;body(&variant.fields,quote!{Self::#name})}).collect::<syn::Result<Vec<_>>>()?;Ok(quote!{match self{#(#arms),*}})},
        Data::Union(_)=>Ok(quote!{::core::option::Option::None}),
    }
}

fn controlled_field_encode(''')
h=X+'🎯️expand-entries/🦀️.rs'
e(h,'controlled_retirement_body, controlled_to_body,','controlled_retirement_body, controlled_to_body, owned_heap_body,')
e(h,'''    agree_with_serde(&input.attrs, &container)?;
    let value_crate = container_crate_path(&container);
    let generics = generics_with_bound(&input.generics, &container.bound, &quote! { #value_crate::FromValue });
''','''    agree_with_serde(&input.attrs, &container)?;
    if container.default && matches!(input.data, Data::Enum(_)) {
        return Err(syn::Error::new_spanned(&input.ident, "#[value(default)] fills missing fields from a struct's own Default and does not support enums (matches serde's own restriction)"));
    }
    let value_crate = container_crate_path(&container);
    let mut generics = generics_with_bound(&input.generics, &container.bound, &quote! { #value_crate::FromValue });
    if container.default && generics.type_params().next().is_some() {
        generics.make_where_clause().predicates.push(syn::parse_quote! { Self: ::core::default::Default });
    }
''')
e(h,'''    let retirement_body = controlled_retirement_body(input, &container, &value_crate)?;
''','''    let retirement_body = controlled_retirement_body(input, &container, &value_crate)?;
    let owned_heap = owned_heap_body(input, &value_crate)?;
''')
e(h,'''            fn retire_decoded(self) { #retirement_body }
''','''            fn retire_decoded(self) { #retirement_body }
            fn owned_heap_bytes(&self) -> ::core::option::Option<usize> { #owned_heap }
''')
# --- codec trait
k=V+'🔁️codec/🦀️.rs'
e(k,'''    /// 🛡️ Holds a completed child until its parent can publish a complete value.
''','''    /// 📏️ Heap bytes this value owns; `None` when the owner cannot measure itself.
    fn owned_heap_bytes(&self) -> Option<usize> { None }

    /// 🌱️ Admits a default its container already built: the heap it owns is charged before the parent takes it, and a refused default retires.
    fn admit_default_controlled(self, control: &mut NativeDecodeControl<'_>) -> Result<Self, ValueError> {
        let value = self.guard_decoded();
        controlled::scalar(control)?;
        let bytes = value.get().owned_heap_bytes().ok_or_else(|| ValueError::new(crate::ValueRefusalKind::UnsupportedOwner, "value owner has no controlled default construction implementation"))?;
        if bytes != 0 { control.charge(bytes)?; }
        Ok(value.take())
    }

    /// 🛡️ Holds a completed child until its parent can publish a complete value.
''')
D='''                fn default_value_controlled(control:&mut NativeDecodeControl<'_>)->Result<Self,ValueError>{controlled::scalar(control)?;Ok(0 as $ty)}
'''
e(k,D,D+'''                fn owned_heap_bytes(&self)->Option<usize>{Some(0)}
''',3)
def after(p,line,add,c=1): e(p,line,line+add,c)
P="fn default_value_controlled(c:&mut NativeDecodeControl<'_>)->Result<Self,ValueError>{"
Z='fn owned_heap_bytes(&self)->Option<usize>'
after(k,P+'controlled::scalar(c)?;Ok(0.0)}\n',Z+'{Some(0)}\n')
after(k,P+'controlled::scalar(c)?;Ok(false)}\n',Z+'{Some(0)}\n')
after(k,P+'controlled::scalar(c)?;Ok(String::new())}\n',Z+'{Some(self.capacity())}\n')
after(k,P+'controlled::scalar(c)?;Ok(Self::new())}\n',Z+'{Some(self.capacity())}\n')
after(k,P+'controlled::scalar(c)}\n',Z+'{Some(0)}\n')
q=V+'🔁️codec/📦️container-codecs/🦀️.rs'
after(q,P+'controlled::scalar(c)?;Ok(None)}\n',Z+'{self.as_ref().map_or(Some(0),T::owned_heap_bytes)}\n')
after(q,P+'controlled::scalar(c)?;Ok(Vec::new())}\n',Z+'{controlled::slots_heap(self.capacity().checked_mul(size_of::<T>()),self)}\n')
S=P+'controlled::scalar(c)?;Ok(Self::new())}\n'
def owner(sig,add):
    src=open(R+q).read();i=src.index(sig);j=src.index('\n',i)+1
    line=src[i:j];assert src.count(line)==1,sig
    e(q,line,line+add)
owner('impl<T: FromValue> FromValue for std::collections::VecDeque<T> {',Z+'{controlled::slots_heap(self.capacity().checked_mul(size_of::<T>()),self)}\n')
owner('impl<T: FromValue, const N: usize> FromValue for [T; N] {',Z+'{controlled::slots_heap(Some(0),self)}\n')
owner('impl<T: FromValue> FromValue for Box<T> {',Z+'{size_of::<T>().checked_add((**self).owned_heap_bytes()?)}\n')
owner('impl<T: FromValue + Eq + std::hash::Hash, S: ControlledValueHasher> FromValue for std::collections::HashSet<T,S> {','    '+Z+'{controlled::slots_heap(controlled::hash_allocation::<T>(self.len()),self)}\n')
owner('impl<T: FromValue + Ord> FromValue for std::collections::BTreeSet<T> {',Z+'{controlled::slots_heap(controlled::tree_heap::<T>(self.len()),self)}\n')
owner('impl<T: FromValue> FromValue for std::collections::BTreeMap<String, T> {',Z+'{controlled::slots_heap(controlled::slots_heap(controlled::tree_heap::<(String,T)>(self.len()),self.keys()),self.values())}\n')
owner('impl FromValue for DslValue {',Z+'{controlled::intrinsic_heap(self)}\n')
owner('impl<T: ?Sized> FromValue for std::marker::PhantomData<T> {',Z+'{Some(0)}\n')
owner('impl<A: FromValue, B: FromValue> FromValue for (A, B) {',Z+'{self.0.owned_heap_bytes()?.checked_add(self.1.owned_heap_bytes()?)}\n')
owner('impl<A: FromValue, B: FromValue, C: FromValue> FromValue for (A, B, C) {',Z+'{self.0.owned_heap_bytes()?.checked_add(self.1.owned_heap_bytes()?)?.checked_add(self.2.owned_heap_bytes()?)}\n')
after(q,"    fn default_value_controlled(control:&mut NativeDecodeControl<'_>)->Result<Self,ValueError>{controlled::scalar(control)?;Ok(Self::new())}\n",'    '+Z+'{controlled::slots_heap(controlled::slots_heap(controlled::hash_allocation::<(K,V)>(self.len()),self.keys()),self.values())}\n')
r=V+'🔁️codec/🛬️controlled/🦀️.rs'
e(r,'\nfn hash_allocation<T>','\npub(crate) fn hash_allocation<T>')
e(r,'''
pub fn hash_map<K,V>(''','''
/// 📏️ Charges a finished tree exactly as its decoder does while it grows.
pub(crate) fn tree_heap<T>(length:usize)->Option<usize>{(0..length).try_fold(0usize,|total,index|total.checked_add(tree_allocation::<T>(index)?))}
/// 📏️ Adds the heap of every held value to the heap of the slots that hold them.
pub(crate) fn slots_heap<'a,T:FromValue+'a>(slots:Option<usize>,values:impl IntoIterator<Item=&'a T>)->Option<usize>{values.into_iter().try_fold(slots?,|total,value|total.checked_add(value.owned_heap_bytes()?))}
/// 📏️ Measures an intrinsic tree over an explicit frontier, so its depth never reaches the call stack.
pub(crate) fn intrinsic_heap(value:&DslValue)->Option<usize>{
    let mut total=0usize;let mut frontier=Vec::new();let mut next=Some(value);
    while let Some(value)=next.take().or_else(||frontier.pop()){
        let bytes=match value{
            DslValue::Null|DslValue::Bool(_)|DslValue::Number(_)=>0,
            DslValue::String(text)=>text.capacity(),
            DslValue::Bytes(bytes)=>bytes.capacity(),
            DslValue::Array(items)=>{frontier.extend(items);items.capacity().checked_mul(size_of::<DslValue>())?},
            DslValue::Object(entries)=>{frontier.extend(entries.iter().map(|(_,value)|value));entries.iter().try_fold(entries.capacity().checked_mul(size_of::<(String,DslValue)>())?,|total,(key,_)|total.checked_add(key.capacity()))?},
        };
        total=total.checked_add(bytes)?;
    }
    Some(total)
}

pub fn hash_map<K,V>(''')
# --- owners with a hand written controlled default
EMPTY='    fn owned_heap_bytes(&self) -> Option<usize> { self.is_empty().then_some(0) }\n'
pg=V+'📦️paged/🦀️.rs'
for sig in ['impl<const N: usize> FromValue for PagedBytes<N> {\n','impl<const N: usize> FromValue for PagedUtf8<N> {\n','impl<V: FromValue, const N: usize> FromValue for PagedMap<V, N> {\n']: after(pg,sig,EMPTY)
after(V+'📋️list/🌐️wire/🦀️.rs','impl<T: FromValue, const N: usize> FromValue for PagedList<T, N> {\n',EMPTY)
after(V+'🗂️ordered/🌐️wire/🦀️.rs','impl<V: super::FromValue> super::FromValue for OrderedMap<V> {\n',EMPTY)
after(V+'🗂️ordered/🧺️set/🌐️wire/🦀️.rs','impl FromValue for OrderedSet {\n',EMPTY)
pc=V+'📋️list/🔗️persistent/🔁️codec/🦀️.rs'
after(pc,"    fn default_value_controlled(control:&mut NativeDecodeControl<'_>)->Result<Self,ValueError>{control.checkpoint()?;Ok(Self::default())}\n",EMPTY)
after(V+'🧬️retained-clone/🗺️ordered-map/🚦️native/🦀️.rs','impl<V:FromValue> FromValue for RetainedOrderedMap<String,V>{\n',' fn owned_heap_bytes(&self)->Option<usize>{self.pages.owned_heap_bytes()}\n')
after('🧰️framework/🔨️modules/📡️replication/🎮️mutation/🗂️map/🦀️.rs','impl<V: FromValue> FromValue for MapDelta<V> {\n',EMPTY)
after('🧰️framework/🔨️modules/🕸️graph/🛂️manifest/🗂️properties/🦀️.rs','impl FromValue for PropertyBag {\n',' fn owned_heap_bytes(&self)->Option<usize>{self.members.owned_heap_bytes()}\n')
after('🧰️framework/🔨️modules/🕸️graph/🛂️manifest/🦀️.rs','impl semio_framework_value::FromValue for PropertyValue {\n','    fn owned_heap_bytes(&self)->Option<usize>{match self{Self::Null|Self::Bool(_)|Self::Number(_)=>Some(0),Self::String(text)=>text.owned_heap_bytes(),Self::Array(values)=>values.owned_heap_bytes(),Self::Object(members)=>members.owned_heap_bytes()}}\n')
# --- native receiving
m=V+'🛬️decode/🧳️owned/🏗️record-machine/🦀️.rs'
e(m,'''/// 🏷️ The static flags of one field of a record.
#[derive(Clone,Copy)]
pub struct FieldShape{pub leaf:bool,pub flat:bool,pub text:bool,pub pure_default:bool}''','''/// 🌱️ How a record fills a field its source does not hold: a phased producer, an inline value without heap, or the record's own container default with the measured heap of that field.
#[derive(Clone,Copy)]
pub enum AbsentField{Phased,Pure,Container(fn()->Option<usize>)}
impl AbsentField{
 /// 🪙️ Selects the inline step for a type whose default owns no heap.
 pub const fn of(pure:bool)->Self{if pure{Self::Pure}else{Self::Phased}}
 fn heap(self)->Result<Option<usize>,ValueError>{match self{Self::Phased=>Ok(None),Self::Pure=>Ok(Some(0)),Self::Container(measure)=>measure().map(Some).ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,"value owner has no controlled default construction implementation"))}}
}

/// 🏷️ The static flags of one field of a record.
#[derive(Clone,Copy)]
pub struct FieldShape{pub leaf:bool,pub flat:bool,pub text:bool,pub absent:AbsentField}''')
e(m,'''if shape.pure_default&&c.stage==0{Ok((fixed(size_of::<Option<T>>()+size_of::<u8>()),1,13))}else{stage(default,false,None)}''','''match if c.stage==0{shape.absent.heap()?}else{None}{Some(capacity_bytes)=>Ok((RetirementDemand{capacity_bytes,..fixed(size_of::<Option<T>>()+size_of::<u8>())},1,13)),None=>stage(default,false,None)}''')
e(m,'''0=>{if shape.pure_default{if let Some(value)=pure(){**pending=Some(value);c.stage=3;*work=1}else{return Err(invalid().into())}}else{c.stage=1;*work=1}}''','''0=>{if let Some(bytes)=shape.absent.heap()?{
    if bytes!=0&&effect.actual().is_some(){return Err(ValueError::invariant("container default allocation marker occupied").into())}
    let value=pure().ok_or_else(invalid)?;if bytes!=0{*effect.actual()=Some(bytes)}
    **pending=Some(value);c.stage=3;*work=1}else{c.stage=1;*work=1}}''')
e(m,'text:false,pure_default:false}','text:false,absent:AbsentField::Phased}')
n=V+'✨️derive/🛬️receive/🦀️.rs'
e(n,'let mut required=Vec::new();let mut flattened=Vec::new();for(index,field)','let mut required=Vec::new();let mut flattened=Vec::new();let mut container=Vec::new();for(index,field)')
e(n,'||attrs.default));flattened.push(attr.flatten);}','||attrs.default));flattened.push(attr.flatten);container.push((!tuple&&attrs.default&&super::takes_container_default(&attr)).then(||(&field.ty,attr.native_octets())));}')
e(n,'''let pure=if !required[index]{let ty=types[index];quote!(<#ty as #owner::NativeDefault>::PURE)}else{quote!(false)};quote!(#machine::FieldShape{leaf:#leaf,flat:#flat,text:#text,pure_default:#pure})};''','''let absent=if let Some((ty,_))=container[index]{let member=&members[index];quote!(Container(||{static HEAP: ::std::sync::OnceLock<Option<usize>>=::std::sync::OnceLock::new();*HEAP.get_or_init(||<#ty as #value::FromValue>::owned_heap_bytes(&<#ty as ::core::clone::Clone>::clone(&#name::__semio_container_default().#member)))}))}else if !required[index]{let ty=types[index];quote!(of(<#ty as #owner::NativeDefault>::PURE))}else{quote!(Phased)};quote!(#machine::FieldShape{leaf:#leaf,flat:#flat,text:#text,absent:#machine::AbsentField::#absent})};''')
e(n,'let pure=if !required[*i]{quote!','let pure=if let Some((ty,octets))=container[*i]{let copied=quote!(<#ty as ::core::clone::Clone>::clone(&#name::__semio_container_default().#member));match(octets,optional(ty)){(false,_)=>quote!(||Some(#copied)),(true,false)=>quote!(||Some(#owner::NativeOctets(#copied))),(true,true)=>quote!(||Some(#copied.map(#owner::NativeOctets)))}}else if !required[*i]{quote!')
e(n,''' let view_ids=live_slots.iter()''',''' let container_default=container.iter().any(Option::is_some).then(||quote!(impl #name{fn __semio_container_default()->&'static Self{static DEFAULT: ::std::sync::OnceLock<#name>=::std::sync::OnceLock::new();DEFAULT.get_or_init(<Self as ::core::default::Default>::default)}}));
 let view_ids=live_slots.iter()''')
e(n,''' Ok(quote!{
 #vis struct #state where''',''' Ok(quote!{
 #container_default
 #vis struct #state where''')
mode=sys.argv[1];B='/private/tmp/claude-501/s/062377882812/scratchpad/original/'
def rd(p):return open(p).read()
def wr(p,t):
    os.makedirs(os.path.dirname(p),exist_ok=True);open(p,'w').write(t)
if mode=='revert':
    for p in dict.fromkeys(x[0] for x in E):
        assert rd(R+p)==rd(O+p),'edited since landing: '+p
    for p in dict.fromkeys(x[0] for x in E): wr(R+p,rd(B+p))
    print('reverted');sys.exit()
state={}
for p,o,nw,c in E:
    s=state.get(p) or rd(R+p)
    if p not in state and mode=='land': wr(B+p,s)
    assert s.count(o)==c,(p[-60:],s.count(o),o[:90])
    state[p]=s.replace(o,nw)
for p,s in state.items(): wr(O+p,s)
if mode=='land':
    for p,s in state.items(): wr(R+p,s)
print(mode,len(state),'files',len(E),'edits')
