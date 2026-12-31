//! 🪢️ Receiving and projection of the record derive: the typed receiving fragments and the ordinary record projection expansion with its input record. See [`super`].

use super::*;

fn receiving_fields(fields:&Fields,construct:proc_macro2::TokenStream,frame:syn::Ident)->proc_macro2::TokenStream{
 let plans=plan_fields(fields);let declared=plans.iter().filter(|plan|!plan.skip).map(|plan|plan.id);let required=plans.iter().filter(|plan|!plan.skip).map(|plan|!plan.optional);let members=plans.iter().map(|plan|{let ident=&plan.ident;let ty=&plan.field_ty;quote!{#ident:Option<#ty>}});let empty=plans.iter().map(|plan|{let ident=&plan.ident;quote!{#ident:None}});
 let bindings=plans.iter().map(|plan|{
  let FieldPlan{ident,id,kind,field_ty,elem_ty,block,..}=plan;
  if plan.skip{return quote!{meter.take(original.receive_none(&mut slot.as_mut().unwrap().#ident))?;}}
  let receive=match kind{
   FieldKind::OptionBytes64=>quote!{meter.take(original.receive_none(&mut slot.as_mut().unwrap().#ident))?;if !matches!(value,::semio_framework_dsl_record::FieldValue::Absent){meter.take(<#elem_ty as ::semio_framework_dsl_record::DslReceivingField>::receive_value(value,slot.as_mut().unwrap().#ident.as_mut().unwrap(),original))?;}},
   FieldKind::OptionScalar(inner)=>quote!{meter.take(original.receive_none(&mut slot.as_mut().unwrap().#ident))?;if !matches!(value,::semio_framework_dsl_record::FieldValue::Absent){meter.take(<#inner as ::semio_framework_dsl_record::DslReceivingField>::receive_value(value,slot.as_mut().unwrap().#ident.as_mut().unwrap(),original))?;}},
   _=>quote!{meter.take(<#field_ty as ::semio_framework_dsl_record::DslReceivingField>::receive_value(value,&mut slot.as_mut().unwrap().#ident,original))?;},
  };
  let receive=if *block||matches!(kind,FieldKind::VecBlockStatements(_)){quote!{{let value=match value{::semio_framework_dsl_record::FieldValue::Block(inner)=>inner.as_ref(),::semio_framework_dsl_record::FieldValue::Absent=>value,_=>return Err(::semio_framework_value::ValueError::literal(::semio_framework_value::ValueRefusalKind::InvalidValue,"expected original receiving block").into())};#receive}}}else{receive};
  quote!{let value=record.get(#id).unwrap_or(&::semio_framework_dsl_record::FieldValue::Absent);#receive}
 });
 let ready=plans.iter().map(|plan|{let ident=&plan.ident;quote!{slot.as_ref().unwrap().#ident.is_some()}});
 let inits=plans.iter().map(|plan|{let ident=&plan.ident;quote!{#ident:slot.as_mut().unwrap().#ident.take().unwrap()}});
 let output=if matches!(fields,Fields::Unit){construct}else{quote!{#construct{#(#inits),*}}};
 quote!{::semio_framework_dsl_record::receiving::receiving_turn(|meter|{::semio_framework_dsl_record::receiving::owned::declared_record(record,&[#((#declared,#required)),*],owner,meter)?;#[derive(::semio_framework_value::RetireOwned)]struct #frame{#(#members),*}meter.take(owner.receive_nested::<#frame,Self,::semio_framework_dsl_record::receiving::NativeSnapshotFailure>(output,&mut |slot,result,marker,failure,original|::semio_framework_dsl_record::receiving::receiving_turn(|meter|{
  let bytes=::std::mem::size_of::<#frame>();meter.take(original.effect(::semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()},marker,failure,&mut |performed,physical|{*slot=Some(#frame{#(#empty),*});*performed=true;*physical=::semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};Ok(())}))?;marker.reset_completed()?;
  #(#bindings)*if result.is_some()||!(true #(&& #ready)*){return Err(::semio_framework_value::ValueError::literal(::semio_framework_value::ValueRefusalKind::InvariantViolated,"typed record lost its retained fields").into())}
  let bytes=::std::mem::size_of::<Self>();meter.take(original.effect(::semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()},marker,failure,&mut |performed,physical|{*result=Some(#output);*performed=true;*physical=::semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};Ok(())}))?;Ok(())
 })))})}
}

pub(super) fn emit_receiving(input:DeriveInput)->proc_macro2::TokenStream{
 let name=&input.ident;
 if let Data::Enum(data)=&input.data{if !data.variants.is_empty()&&data.variants.iter().all(|variant|matches!(variant.fields,Fields::Unit)){
  let arms=data.variants.iter().enumerate().map(|(ordinal,variant)|{let ident=&variant.ident;let ordinal=ordinal as u32;quote!{#ordinal=>Ok(#name::#ident)}}).collect::<Vec<_>>();
  let arms_owned=arms.clone();
  return quote!{
   impl ::semio_framework_dsl_record::DslReceivingField for #name where #name:Copy{fn receive_value(value:&::semio_framework_dsl_record::FieldValue,output:&mut Option<Self>,owner:&mut ::semio_framework_dsl_record::receiving::NativeSnapshotDecodeOwner<'_,'_>)->::semio_framework_value::RetainedWorkOutcome<(),::semio_framework_dsl_record::receiving::NativeSnapshotFailure>{if output.is_some(){return ::semio_framework_value::RetainedWorkOutcome{result:Err(::semio_framework_value::ValueError::literal(::semio_framework_value::ValueRefusalKind::InvariantViolated,"typed receiving output slot must be empty").into()),work:0}}::semio_framework_dsl_record::receiving::receiving_turn(|meter|{meter.admit(owner.native())?;let result=match value{::semio_framework_dsl_record::FieldValue::Enum(ordinal)=>match *ordinal{#(#arms,)* _=>Err(::semio_framework_dsl_record::receiving::owned::invalid())},_=>Err(::semio_framework_dsl_record::receiving::owned::invalid())};let result=result.map_err(::semio_framework_dsl_record::receiving::NativeSnapshotFailure::from)?;meter.take(owner.receive_copy(output,result))?;Ok(())})}}
   impl ::semio_framework_dsl_record::receiving::owned::scalar_sealed::Sealed for #name{}
   impl ::semio_framework_dsl_record::receiving::owned::OwnedScalar for #name{fn creation_bytes()->usize{::core::mem::size_of::<Self>()}fn take_source(source:&mut Option<::semio_framework_dsl_record::FieldValue>)->Result<Self,::semio_framework_value::ValueError>{let Some(::semio_framework_dsl_record::FieldValue::Enum(ordinal))=source.as_ref()else{return Err(::semio_framework_dsl_record::receiving::owned::invalid())};let output:Result<Self,::semio_framework_value::ValueError>=match *ordinal{#(#arms_owned,)* _=>Err(::semio_framework_dsl_record::receiving::owned::invalid())};let output=output?;source.take();Ok(output)}}
   impl ::semio_framework_dsl_record::receiving::owned::DslOwnedReceivingField for #name{type Cursor=::semio_framework_dsl_record::receiving::owned::ScalarReceiving<Self>;fn receiving_cursor()->Self::Cursor{::core::default::Default::default()}}
  };
 }}
 let name=&input.ident;
 let synchronous=match &input.data{
  Data::Struct(data)=>{
   if !matches!(data.fields,Fields::Named(_)|Fields::Unit){return syn::Error::new_spanned(&input,"DslReceiving records require named fields").to_compile_error()}
   let body=receiving_fields(&data.fields,quote!{Self},quote::format_ident!("__{}ReceivingFrame",name));
   quote!{impl ::semio_framework_dsl_record::DslReceivingRecord for #name{fn receive_record(record:&::semio_framework_dsl_record::RecordValue,output:&mut Option<Self>,owner:&mut ::semio_framework_dsl_record::receiving::NativeSnapshotDecodeOwner<'_,'_>)->::semio_framework_value::RetainedWorkOutcome<(),::semio_framework_dsl_record::receiving::NativeSnapshotFailure>{#body}}impl ::semio_framework_dsl_record::DslReceivingField for #name{fn receive_value(value:&::semio_framework_dsl_record::FieldValue,output:&mut Option<Self>,owner:&mut ::semio_framework_dsl_record::receiving::NativeSnapshotDecodeOwner<'_,'_>)->::semio_framework_value::RetainedWorkOutcome<(),::semio_framework_dsl_record::receiving::NativeSnapshotFailure>{match value{::semio_framework_dsl_record::FieldValue::Record(record)=><Self as ::semio_framework_dsl_record::DslReceivingRecord>::receive_record(record,output,owner),_=>::semio_framework_value::RetainedWorkOutcome{result:Err(::semio_framework_value::ValueError::literal(::semio_framework_value::ValueRefusalKind::InvalidValue,"expected original receiving record").into()),work:0}}}}}
  },
  Data::Enum(data)=>{
   let block=parse_field_attrs(&input.attrs).block;let receives_statement=!block;
   let unblock=if block{quote!{let value=match value{::semio_framework_dsl_record::FieldValue::Block(inner)=>inner.as_ref(),_=>return ::semio_framework_value::RetainedWorkOutcome{result:Err(::semio_framework_value::ValueError::literal(::semio_framework_value::ValueRefusalKind::InvalidValue,"typed variant field requires a block").into()),work:0}};}}else{quote!()};
   let arms=data.variants.iter().map(|variant|{let attrs=parse_field_attrs(&variant.attrs);let ident=&variant.ident;let keyword=attrs.key.unwrap_or_else(||to_kebab(&ident.to_string()));let body=match &variant.fields{Fields::Unnamed(fields)if fields.unnamed.len()==1=>{let ty=&fields.unnamed[0].ty;quote!{owner.receive_nested::<#ty,Self,::semio_framework_dsl_record::receiving::NativeSnapshotFailure>(output,&mut |slot,result,marker,failure,original|::semio_framework_dsl_record::receiving::receiving_turn(|meter|{meter.take(<#ty as ::semio_framework_dsl_record::DslReceivingRecord>::receive_record(record,slot,original))?;if slot.is_none()||result.is_some(){return Err(::semio_framework_value::ValueError::literal(::semio_framework_value::ValueRefusalKind::InvariantViolated,"typed variant lost its retained fields").into())}let bytes=::std::mem::size_of::<Self>();meter.take(original.effect(::semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_depth:1,..Default::default()},marker,failure,&mut |performed,physical|{*result=Some(Self::#ident(slot.take().unwrap()));*performed=true;*physical=::semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};Ok(())}))?;Ok(())}))}},fields=>receiving_fields(fields,quote!{Self::#ident},quote::format_ident!("__{}{}ReceivingFrame",name,ident))};quote!{#keyword=>{#body}}});
   quote!{impl ::semio_framework_dsl_record::DslReceivingVariants for #name{fn receive_named_record(keyword:&str,record:&::semio_framework_dsl_record::RecordValue,output:&mut Option<Self>,owner:&mut ::semio_framework_dsl_record::receiving::NativeSnapshotDecodeOwner<'_,'_>)->::semio_framework_value::RetainedWorkOutcome<(),::semio_framework_dsl_record::receiving::NativeSnapshotFailure>{match keyword{#(#arms,)*_=>::semio_framework_value::RetainedWorkOutcome{result:Err(::semio_framework_value::ValueError::literal(::semio_framework_value::ValueRefusalKind::InvalidValue,"unknown original receiving variant").into()),work:0}}}}impl ::semio_framework_dsl_record::DslReceivingField for #name{const RECEIVES_STATEMENT:bool=#receives_statement;fn receive_statement(keyword:&str,record:&::semio_framework_dsl_record::RecordValue,output:&mut Option<Self>,owner:&mut ::semio_framework_dsl_record::receiving::NativeSnapshotDecodeOwner<'_,'_>)->::semio_framework_dsl_record::receiving::ReceivingOutcome{<Self as ::semio_framework_dsl_record::DslReceivingVariants>::receive_named_record(keyword,record,output,owner)}fn receive_value(value:&::semio_framework_dsl_record::FieldValue,output:&mut Option<Self>,owner:&mut ::semio_framework_dsl_record::receiving::NativeSnapshotDecodeOwner<'_,'_>)->::semio_framework_value::RetainedWorkOutcome<(),::semio_framework_dsl_record::receiving::NativeSnapshotFailure>{#unblock match value{::semio_framework_dsl_record::FieldValue::Statements(items) if items.len()==1=><Self as ::semio_framework_dsl_record::DslReceivingVariants>::receive_named_record(&items[0].0,&items[0].1,output,owner),_=>::semio_framework_value::RetainedWorkOutcome{result:Err(::semio_framework_value::ValueError::literal(::semio_framework_value::ValueRefusalKind::InvalidValue,"typed variant field requires exactly one tagged statement").into()),work:0}}}}}
  },
  _=>syn::Error::new_spanned(&input,"DslReceiving requires a record or tagged variants").to_compile_error(),
 };let owned=owned_receiving::emit_owned_receiving(&input);quote!{#synchronous #owned}
}

pub(super) struct ProjectionInput { pub(super) spec: syn::Ident, pub(super) to: syn::Ident, pub(super) from: syn::Ident, pub(super) declaration: DeriveInput }

impl syn::parse::Parse for ProjectionInput {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        let spec = input.parse()?; input.parse::<syn::Token![,]>()?;
        let to = input.parse()?; input.parse::<syn::Token![,]>()?;
        let from = input.parse()?; input.parse::<syn::Token![;]>()?;
        Ok(Self { spec, to, from, declaration: input.parse()? })
    }
}

pub(super) fn emit_projection(input: DeriveInput, spec: syn::Ident, to: syn::Ident, from: syn::Ident) -> proc_macro2::TokenStream {
    if let Some(error)=custody_field_error(&input){return error;}
    let name = input.ident.clone();
    let container = parse_container_attrs(&input);
    let Data::Struct(data) = &input.data else {
        return syn::Error::new_spanned(&input, "RecordProjection only supports structs").to_compile_error();
    };
    let (spec_exprs, to_value_stmts, from_value_stmts, field_idents) = record_codegen(&data.fields);
    let field_initializers = field_inits(&field_idents);
    let keyword_expr = match &container.keyword {
        Some(k) => quote! { Some(#k.to_string()) },
        None => quote! { None },
    };
    let layout_expr = if container.lines_layout {
        quote! { ::semio_framework_dsl_record::RecordLayout::Lines }
    } else {
        quote! { ::semio_framework_dsl_record::RecordLayout::Inline }
    };

    let borrowed=borrowed_record_owner_codegen(&input,false);
    let expanded = quote! {
        #borrowed
        impl #name {
            pub fn #spec() -> ::semio_framework_dsl_record::RecordSpec {
                ::semio_framework_dsl_record::RecordSpec::new_owned(#keyword_expr, #layout_expr, vec![ #(#spec_exprs),* ])
            }
            pub fn #to(&self) -> ::semio_framework_dsl_record::RecordValue {
                let mut record = ::semio_framework_dsl_record::RecordValue::default();
                #(#to_value_stmts)*
                record
            }
            pub fn #from(record: &::semio_framework_dsl_record::RecordValue) -> Result<Self, ::semio_framework_dsl_record::TextError> {
                #(#from_value_stmts)*
                Ok(Self { #(#field_initializers),* })
            }
        }

    };
    expanded
}
