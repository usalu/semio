#[test]
fn cancellation_drains_only_admitted_receiving_children_and_returns_typed_faults() {
    use ingress_owner::{NativeIngressClose as C, NativeIngressStep as S, NativePasteIngress as Ingress};
    for (mode,steps) in [(Mode::Normal,1),(Mode::Normal,2),(Mode::Normal,24),(Mode::Typed,24)] {
        let mut ingress=std::pin::pin!(Ingress::<App>::default());
        let mut request=ArtifactReservedToolJobRequest{tool_id:"paste",source_binding:Binding,mode,marker:std::marker::PhantomData};
        let mut cx=StepContext{retiring:false,cancelled:false,units:8,work:0,lifetime:std::marker::PhantomData};
        for _ in 0..steps{
            if ingress.as_mut().advance(&mut request,2,&mut cx).unwrap()!=S::Pending{break}
        }
        let mut native_fault=None;
        let mut packet_fault=None;
        assert!(ingress.as_mut().close_receiving(&mut request,2,&mut native_fault,&mut packet_fault,&mut cx).is_err());
        cx.cancelled=true;
        cx.retiring=true;
        let mut result=C::Pending;
        for _ in 0..24{
            result=ingress.as_mut().close_receiving(&mut request,2,&mut native_fault,&mut packet_fault,&mut cx).unwrap();
            if result!=C::Pending{break}
        }
        assert!(native_fault.is_none());
        assert_eq!(packet_fault.is_some(),matches!(mode,Mode::Typed));
        assert_eq!(result,if matches!(mode,Mode::Typed){C::FaultsResident}else{C::ReceivingDrained});
    }
}
