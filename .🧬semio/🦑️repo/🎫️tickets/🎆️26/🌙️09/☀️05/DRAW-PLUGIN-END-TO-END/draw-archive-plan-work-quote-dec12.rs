
#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::RetainedCloneGrant;
    use semio_framework_value_control_contract::AuthoringWallet;

    #[test]
    fn packet_work_preflight_preserves_actual_receipts() {
        let grant = RetainedCloneGrant {
            maximum_items: 4, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096,
            maximum_release_bytes: 4096, maximum_depth: 64,
        };
        let build: [fn(&mut RetainedAllocationEffect<'_>) -> Result<Option<(PlanBytes,RetainedCloneProgress)>,ValueError>; 3] = [
            |effect| PlanBytes::root_funded(1,0,[17;32],32,1,effect),
            |effect| PlanBytes::complete_funded(1,1,effect),
            |effect| PlanBytes::close_funded(1,effect),
        ];
        for (make,kind) in build.into_iter().zip(["root","complete","close"]) {
            let stock = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 64 * 1024, maximum_capacity_bytes: 64 * 1024, ..grant };
            let mut wallet = AuthoringWallet::new(stock,4096);
            for bound in [0,17,255] {
                let refused=wallet.run(grant,bound,make).unwrap().unwrap();
                assert!(refused.output.unwrap().is_none());
                assert_eq!(refused.performed,0);
            }
            let accepted=wallet.run(grant,256,make).unwrap().unwrap();
            assert_eq!(accepted.performed,256);
            let (packet,receipt)=accepted.output.unwrap().unwrap();
            wallet.post(receipt).unwrap();
            let text_len=packet.as_bytes().len() as u64;
            let refused=wallet.run(grant,text_len-1,|effect|packet.to_owned_funded(effect)).unwrap().unwrap();
            assert!(refused.output.unwrap().is_none());
            assert_eq!(refused.performed,0);
            let accepted=wallet.run(grant,text_len,|effect|packet.to_owned_funded(effect)).unwrap().unwrap();
            assert_eq!(accepted.performed,u128::from(text_len));
            let (text,receipt)=accepted.output.unwrap().unwrap();
            assert_eq!(text.as_bytes(),packet.as_bytes());
            wallet.post(receipt).unwrap();
            println!("archive-packet {kind} {text}");
        }
    }
}
